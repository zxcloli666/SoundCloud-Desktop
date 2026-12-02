use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use tokio::sync::oneshot;
use voice_engine::{CommandEvent, DecisionEvent, Outcome};

use super::execute::{Context, StepKind, StepResult, execute};
use super::port::Port;
use super::rows::{Group, row_of, view_of};
use super::undo::{Stack, TTL_MS, revert};
use crate::handle::VoiceHandle;
use crate::history::VoiceSource;
use crate::island::{Island, VoiceIslandItem, VoiceIslandView};
use crate::live::VoiceUndo;
use crate::readings::spoken;
use crate::shown::Shown;
use crate::texts::{ReplyKey, Vars, address_of, reply};
use crate::types::VoiceLanguage;

pub trait Sink: Send + Sync {
    fn done(&self, id: &str, outcome: Outcome);
    fn reread(&self, id: &str) -> bool;
}

pub struct Deps {
    pub port: Arc<dyn Port>,
    pub voice: VoiceHandle,
    pub island: Island,
    pub undo: Shown<Option<VoiceUndo>>,
    pub sink: Arc<dyn Sink>,
    pub source: fn(voice_engine::Source) -> VoiceSource,
}

enum Job {
    Command(Box<CommandEvent>),
    Undo(String, oneshot::Sender<bool>),
}

pub struct Executor {
    jobs: Sender<Job>,
}

pub struct Runner {
    deps: Deps,
    stack: Stack,
    group: Option<Group>,
}

impl Executor {
    pub fn start(deps: Deps) -> Self {
        let (jobs, inbox) = channel();
        let mut runner = Runner::new(deps);
        let _ = std::thread::Builder::new()
            .name("voice-exec".into())
            .spawn(move || runner.run(inbox));
        Self { jobs }
    }

    pub fn enqueue(&self, command: CommandEvent) {
        let _ = self.jobs.send(Job::Command(Box::new(command)));
    }

    pub fn undo(&self, id: String) -> oneshot::Receiver<bool> {
        let (tx, rx) = oneshot::channel();
        let _ = self.jobs.send(Job::Undo(id, tx));
        rx
    }
}

fn pairs_of(pick: &voice_engine::ScoredEvent) -> Vec<(String, String)> {
    let Some(said) = &pick.said else {
        return Vec::new();
    };
    vec![
        (
            pick.entity.name.clone(),
            said.name.clone().unwrap_or_default(),
        ),
        (
            pick.entity.artist.clone(),
            said.artist.clone().unwrap_or_default(),
        ),
    ]
}

impl Runner {
    pub fn new(deps: Deps) -> Self {
        Self {
            deps,
            stack: Stack::default(),
            group: None,
        }
    }

    fn run(&mut self, inbox: Receiver<Job>) {
        while let Ok(job) = inbox.recv() {
            match job {
                Job::Command(command) => self.handle(&command),
                Job::Undo(id, answer) => {
                    let _ = answer.send(self.undo_by_id(&id));
                }
            }
        }
    }

    fn language(&self) -> VoiceLanguage {
        self.deps.voice.config().language
    }

    fn publish_undo(&mut self) {
        let now = self.deps.voice.now();
        self.stack.forget_stale(now);
        let view = self.deps.port.view();
        let top = self.stack.top_valid(now, &view).map(|entry| VoiceUndo {
            id: entry.id.clone(),
            until: entry.at + TTL_MS,
        });
        self.deps.undo.put(top);
    }

    fn learn(&self, cmd: &CommandEvent, res: &StepResult) {
        if res.kind != StepKind::Done {
            return;
        }
        if let Some(DecisionEvent::Act { pick }) = &cmd.decision {
            let pairs = pairs_of(pick);
            if !pairs.is_empty() {
                self.deps.voice.learn_readings(&pairs);
            }
        }
    }

    fn voiced(&self, mut res: StepResult) -> StepResult {
        if self.language() == VoiceLanguage::Ru && !res.outcome.speech.is_empty() {
            res.outcome.speech = spoken(&self.deps.voice.readings(), &res.outcome.speech);
        }
        res
    }

    pub fn handle(&mut self, cmd: &CommandEvent) {
        let config = self.deps.voice.config();
        let mut ctx = Context {
            language: config.language,
            address: address_of(&config.listener, &config.relation),
            now: self.deps.voice.now(),
            stack: &mut self.stack,
        };
        let res = execute(cmd, &*self.deps.port, &mut ctx);
        self.learn(cmd, &res);
        let res = self.voiced(res);
        self.finish(cmd, res);
    }

    pub fn finish(&mut self, cmd: &CommandEvent, res: StepResult) {
        if res.refusal.is_some() && self.deps.sink.reread(&cmd.id) {
            return;
        }
        let now = self.deps.voice.now();
        let mut group = Group::of(cmd, self.group.take());
        group.add(&res);
        if let Some(view) = view_of(cmd, &res, &group, now) {
            self.deps.island.set(view);
        }
        let previous = self
            .deps
            .voice
            .history()
            .into_iter()
            .find(|row| row.id == group.id);
        let source = (self.deps.source)(cmd.source);
        if let Some(row) = row_of(cmd, &res, &group, previous.as_ref(), source, now) {
            self.deps.voice.add_row(row);
        }
        self.group = Some(group);
        self.publish_undo();
        if res.kind != StepKind::Ask {
            self.deps.sink.done(&cmd.id, res.outcome);
        }
    }

    pub fn undo_by_id(&mut self, id: &str) -> bool {
        let now = self.deps.voice.now();
        if !self.stack.valid(id, now, &self.deps.port.view()) {
            return false;
        }
        let Some(entry) = self.stack.take(id) else {
            return false;
        };
        revert(entry, &*self.deps.port);
        self.deps.voice.mark_undone(id);
        let said = reply(self.language(), ReplyKey::Undo, &Vars::default());
        self.deps.island.set(VoiceIslandView::Done {
            id: format!("{id}:undo"),
            heard: String::new(),
            items: vec![VoiceIslandItem {
                intent: crate::history::VoiceIntent::Undo,
                entity: None,
                display: said.display,
            }],
            undo: false,
            at: now,
        });
        self.publish_undo();
        true
    }
}
