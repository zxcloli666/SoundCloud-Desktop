use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;
use tokio::sync::mpsc;
use voice_chat::ChatEvent;
use voice_engine::CommandEvent;

use super::{ActiveHandle, ChatSession, TurnEffects, voiced};
use crate::chat::context::candidates_of;
use crate::chat::step::ChatStep;
use crate::chat::stream::Refused;
use crate::chat::turn::{ChatRequest, MAX_ROUNDS, TurnHooks, TurnStatus, run_turn};
use crate::chat::unanswered::ActiveTurn;
use crate::chat::wire::send_wire;
use crate::exec::undo::Stack;
use crate::tools::{Ran, ToolEnv, TurnCache};
use crate::types::{VoiceLanguage, VoiceMode};

#[derive(Clone)]
struct Turn {
    cmd: CommandEvent,
    language: VoiceLanguage,
    now: i64,
    stack: Arc<Mutex<Stack>>,
    cache: Arc<Mutex<TurnCache>>,
    effects: Arc<Mutex<TurnEffects>>,
}

impl ChatSession {
    pub fn run_step(&self, cmd: &CommandEvent, stack: &mut Stack) -> ChatStep {
        self.rt.block_on(self.run_step_async(cmd, stack))
    }

    pub async fn run_step_async(&self, cmd: &CommandEvent, stack: &mut Stack) -> ChatStep {
        let now = self.voice.now();
        let text = self.joined_text(&cmd.id, &cmd.heard, now);
        let candidates = candidates_of(cmd);
        let quiet = voiced(cmd.source);
        let token = self.begin_turn(cmd);
        if !self.resting() {
            self.open_hud(cmd, "");
        }
        let turn = Turn {
            cmd: cmd.clone(),
            language: self.voice.config().language,
            now,
            stack: Arc::new(Mutex::new(std::mem::take(stack))),
            cache: Arc::new(Mutex::new(TurnCache::seeded(&candidates))),
            effects: Arc::default(),
        };
        let acting = turn.clone();
        let end = run_turn(TurnHooks {
            id: cmd.id.clone(),
            speak: self.speaks(cmd.source),
            rounds: MAX_ROUNDS,
            token,
            body: |results: &[voice_chat::CallResult]| {
                self.build_body(&text, &candidates, results, now, quiet)
            },
            send: move |request: ChatRequest, tx: mpsc::UnboundedSender<ChatEvent>| {
                self.send_round(request, tx)
            },
            act: move |name: String, args: Value| self.act(name, args, acting.clone()),
            on_say: |delta: &str| {
                self.mark_answered(&cmd.id);
                self.reply.append(&cmd.id, delta);
            },
            on_mark: |mark: &crate::history::VoiceToolMark| {
                self.mark_answered(&cmd.id);
                self.reply.mark(&cmd.id, mark.clone());
            },
        })
        .await;

        *stack = std::mem::take(&mut *turn.stack.lock().unwrap_or_else(PoisonError::into_inner));
        self.end_turn(&cmd.id);
        if end.status == TurnStatus::Ok {
            self.record_ok(&text, &end);
        }
        let effects = turn.effects.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(on) = effects.talk {
            self.set_talking(on);
        }
        ChatStep {
            end,
            undo: effects.undo,
            ask: effects.ask,
            talk: effects.talk,
        }
    }

    fn begin_turn(&self, cmd: &CommandEvent) -> tokio_util::sync::CancellationToken {
        let token = tokio_util::sync::CancellationToken::new();
        *self.active.lock().unwrap_or_else(PoisonError::into_inner) = Some(ActiveHandle {
            turn: ActiveTurn {
                id: cmd.id.clone(),
                heard: cmd.heard.clone(),
                answered: false,
            },
            token: token.clone(),
        });
        token
    }

    fn end_turn(&self, id: &str) {
        let mut slot = self.active.lock().unwrap_or_else(PoisonError::into_inner);
        if slot.as_ref().is_some_and(|active| active.turn.id == id) {
            *slot = None;
        }
    }

    async fn send_round(
        &self,
        request: ChatRequest,
        tx: mpsc::UnboundedSender<ChatEvent>,
    ) -> Result<(), Refused> {
        let resting = self
            .rest
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .refused(self.voice.now());
        if let Some(refused) = resting {
            return Err(refused);
        }
        let cfg = self.voice.config();
        let result = if cfg.mode == VoiceMode::Custom {
            match &self.direct {
                Some(direct) => {
                    direct
                        .send(
                            &cfg.custom_llm,
                            self.sink.clone(),
                            self.rounds.clone(),
                            self.patience,
                            request,
                            tx,
                        )
                        .await
                }
                None => Err(Refused::new("unavailable")),
            }
        } else {
            match self.ahead.take(&request.id) {
                Some(adopted) => adopted.run(tx).await,
                None => {
                    let (api, sink, rounds) =
                        (self.api.clone(), self.sink.clone(), self.rounds.clone());
                    send_wire(api, sink, rounds, self.patience, request, tx).await
                }
            }
        };
        if let Err(refused) = &result {
            self.rest
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .note_failure(refused.code, self.voice.now());
        }
        result
    }

    async fn act(&self, name: String, args: Value, turn: Turn) -> Option<Ran> {
        let (tools, port, voice) = (self.tools.clone(), self.port.clone(), self.voice.clone());
        let called = name.clone();
        let ran = tokio::task::spawn_blocking(move || {
            let mut stack = turn.stack.lock().unwrap_or_else(PoisonError::into_inner);
            let mut cache = turn.cache.lock().unwrap_or_else(PoisonError::into_inner);
            let mut env = ToolEnv {
                cmd: &turn.cmd,
                language: turn.language,
                now: turn.now,
                stack: &mut stack,
                cache: &mut cache,
                port: &*port,
                notes: &voice,
                undo: false,
                ask: false,
                talk: None,
            };
            let ran = tools.run(&name, &args, &mut env);
            turn.effects
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .absorb(&env);
            ran
        })
        .await;
        ran.unwrap_or_else(|_| Some(self.tools.crashed(&called)))
    }
}
