use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use sc_api::Api;
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;
use voice_engine::{Chat, Command, Engine, HeardEvent, Source};

use super::ahead::{Ahead, starts_ahead};
use super::dialog::Exchange;
use super::direct::DirectLlm;
use super::reply::LiveReply;
use super::rest::Rest;
use super::stream::{CancelledRing, Patience};
use super::turn::ChatRequest;
use super::unanswered::{ActiveTurn, Unanswered};
use super::wire::send_wire;
use crate::exec::Port;
use crate::handle::VoiceHandle;
use crate::island::Island;
use crate::live::{VoiceChat, VoiceReply};
use crate::shown::Shown;
use crate::tools::{Registry, ToolEnv};
use crate::types::VoiceMode;

mod hud;
mod memory;
mod run;

pub const REPLY_KEPT: usize = 600;

pub trait ChatSink: Send + Sync {
    fn send_chat(&self, id: String, step: Chat);
}

impl ChatSink for Engine {
    fn send_chat(&self, id: String, step: Chat) {
        self.send(Command::Chat { id, step });
    }
}

pub struct SessionDeps {
    pub api: Api,
    pub voice: VoiceHandle,
    pub port: Arc<dyn Port>,
    pub sink: Arc<dyn ChatSink>,
    pub island: Island,
    pub reply: Shown<VoiceReply>,
    pub chat: Shown<VoiceChat>,
    pub star: Arc<AtomicBool>,
    pub patience: Patience,
    pub rt: Handle,
}

struct ActiveHandle {
    turn: ActiveTurn,
    token: CancellationToken,
}

#[derive(Default)]
struct TurnEffects {
    undo: bool,
    ask: bool,
    talk: Option<bool>,
}

impl TurnEffects {
    fn absorb(&mut self, env: &ToolEnv<'_>) {
        self.undo = self.undo || env.undo;
        self.ask = self.ask || env.ask;
        if env.talk.is_some() {
            self.talk = env.talk;
        }
    }
}

pub struct ChatSession {
    api: Api,
    direct: Option<Arc<DirectLlm>>,
    voice: VoiceHandle,
    port: Arc<dyn Port>,
    sink: Arc<dyn ChatSink>,
    island: Island,
    reply: LiveReply,
    chat: Shown<VoiceChat>,
    star: Arc<AtomicBool>,
    talking: Arc<AtomicBool>,
    patience: Patience,
    rounds: Arc<CancelledRing>,
    ahead: Arc<Ahead>,
    rest: Arc<Mutex<Rest>>,
    dialog: Arc<Mutex<Vec<Exchange>>>,
    unanswered: Arc<Mutex<Unanswered>>,
    active: Arc<Mutex<Option<ActiveHandle>>>,
    tools: Arc<Registry>,
    rt: Handle,
}

fn voiced(source: Source) -> bool {
    source != Source::Typed
}

impl ChatSession {
    pub fn new(deps: SessionDeps) -> Self {
        let tools = Arc::new(Registry::for_port(&*deps.port));
        let reply = LiveReply::new(deps.reply, deps.rt.clone());
        Self {
            api: deps.api,
            direct: None,
            voice: deps.voice,
            port: deps.port,
            sink: deps.sink,
            island: deps.island,
            reply,
            chat: deps.chat,
            star: deps.star,
            talking: Arc::default(),
            patience: deps.patience,
            rounds: Arc::default(),
            ahead: Arc::default(),
            rest: Arc::default(),
            dialog: Arc::default(),
            unanswered: Arc::default(),
            active: Arc::default(),
            tools,
            rt: deps.rt,
        }
    }

    pub fn with_direct(mut self, direct: Arc<DirectLlm>) -> Self {
        self.direct = Some(direct);
        self
    }

    pub fn chat_on(&self) -> bool {
        if !self.star.load(Ordering::Relaxed) {
            return false;
        }
        let cfg = self.voice.config();
        match cfg.mode {
            VoiceMode::Server | VoiceMode::Hybrid | VoiceMode::Custom => true,
            VoiceMode::Pc => cfg.llm,
        }
    }

    pub fn resting(&self) -> bool {
        let now = self.voice.now();
        self.rest
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .resting(now)
            .is_some()
    }

    pub fn set_talking(&self, on: bool) {
        self.talking.store(on, Ordering::Relaxed);
        self.chat.change(|chat| chat.talk_mode = on);
    }

    pub fn start_ahead(&self, heard: &HeardEvent) {
        if self.voice.config().mode == VoiceMode::Custom {
            return;
        }
        if !starts_ahead(&heard.heard, self.chat_on(), self.resting()) {
            return;
        }
        let now = self.voice.now();
        let text = self.joined_text(&heard.id, &heard.heard, now);
        let body = self.build_body(&text, &[], &[], now, voiced(heard.source));
        let request = ChatRequest {
            id: heard.id.clone(),
            speak: self.speaks(heard.source),
            body,
        };
        let (api, sink, rounds, patience) = (
            self.api.clone(),
            self.sink.clone(),
            self.rounds.clone(),
            self.patience,
        );
        let (cancel_rounds, cancel_sink, cancel_id) =
            (self.rounds.clone(), self.sink.clone(), heard.id.clone());
        self.ahead.start(
            &self.rt,
            heard.id.clone(),
            move |tx| send_wire(api, sink, rounds, patience, request, tx),
            move || {
                cancel_rounds.cancel(&cancel_id);
                cancel_sink.send_chat(cancel_id, Chat::Cancel);
            },
        );
    }

    pub fn keep_ahead(&self, id: &str) {
        self.ahead.keep_only(id);
    }

    pub fn drop_ahead(&self, id: &str) {
        self.ahead.drop_id(id);
    }

    pub fn stop(&self, id: &str) {
        let now = self.voice.now();
        let active = {
            let slot = self.active.lock().unwrap_or_else(PoisonError::into_inner);
            slot.as_ref()
                .filter(|active| active.turn.id == id)
                .map(|active| (active.turn.clone(), active.token.clone()))
        };
        if let Some((turn, token)) = active {
            self.unanswered
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .leave(&turn, now);
            token.cancel();
            self.reply.cancel(id);
            self.chat.change(|chat| {
                chat.busy = false;
                chat.phase = None;
            });
        }
        self.rounds.cancel(id);
        self.sink.send_chat(id.to_owned(), Chat::Cancel);
    }

    pub fn interrupt(&self) {
        let id = self
            .active
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map(|active| active.turn.id.clone());
        if let Some(id) = id {
            self.stop(&id);
        }
    }

    pub fn cancel_all(&self) {
        self.interrupt();
        self.ahead.leave();
    }

    pub fn on_engine_cancelled(&self, id: &str) {
        self.ahead.drop_id(id);
        self.stop(id);
    }

    pub fn shutdown(&self) {
        self.cancel_all();
        self.reply.shutdown();
        if let Some(direct) = &self.direct {
            direct.llama().shutdown();
        }
    }

    fn resting_until(&self) -> Option<i64> {
        let now = self.voice.now();
        self.rest
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .until(now)
    }

    fn speaks(&self, source: Source) -> bool {
        voiced(source) && self.voice.config().speak.replies
    }

    fn mark_answered(&self, id: &str) {
        let mut slot = self.active.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(active) = slot.as_mut().filter(|a| a.turn.id == id) {
            active.turn.answered = true;
        }
    }
}
