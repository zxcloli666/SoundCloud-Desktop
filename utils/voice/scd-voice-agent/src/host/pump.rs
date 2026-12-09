use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use voice_engine::{Command, Event, Outcome, State};

use super::link::Link;
use crate::history::VoiceSource;
use crate::island::VoiceIslandView;
use crate::live::{VoiceError, VoiceErrorCode, VoiceHeard, VoiceLevel, VoicePhase, VoicePreview};

const HEARD_EVERY: Duration = Duration::from_millis(100);
const LEVEL_EVERY: Duration = Duration::from_millis(33);

struct Pump {
    link: Arc<Link>,
    pending: Option<String>,
    wrote: Instant,
    leveled: Instant,
}

pub fn spawn(link: Arc<Link>, events: Receiver<Event>) -> Option<std::thread::JoinHandle<()>> {
    std::thread::Builder::new()
        .name("voice-events".into())
        .spawn(move || {
            let mut pump = Pump {
                link,
                pending: None,
                wrote: Instant::now() - HEARD_EVERY,
                leveled: Instant::now() - LEVEL_EVERY,
            };
            loop {
                match events.recv_timeout(HEARD_EVERY) {
                    Ok(event) => pump.handle(event),
                    Err(RecvTimeoutError::Timeout) => pump.flush(),
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        })
        .ok()
}

fn phase(state: State) -> VoicePhase {
    match state {
        State::Idle => VoicePhase::Idle,
        State::Listening => VoicePhase::Listening,
        State::Thinking => VoicePhase::Thinking,
        State::Asking => VoicePhase::Asking,
        State::Speaking => VoicePhase::Speaking,
    }
}

pub fn source(source: voice_engine::Source) -> VoiceSource {
    match source {
        voice_engine::Source::Hotkey => VoiceSource::Hotkey,
        voice_engine::Source::Headset => VoiceSource::Headset,
        voice_engine::Source::Wake => VoiceSource::Wake,
        voice_engine::Source::Button => VoiceSource::Button,
        voice_engine::Source::Hud => VoiceSource::Hud,
        voice_engine::Source::Typed => VoiceSource::Typed,
    }
}

impl Pump {
    fn handle(&mut self, event: Event) {
        let slices = &self.link.slices;
        match event {
            Event::State(event) => {
                let next = phase(event.state);
                let was = slices.state.get().phase;
                let previewing = slices.preview.get().playing.is_some();
                if let Some(chat) = self.link.chat_session() {
                    chat.set_talking(event.talking);
                    if next == VoicePhase::Listening
                        && !event.follow
                        && was != VoicePhase::Listening
                    {
                        chat.interrupt();
                    }
                }
                self.link
                    .island
                    .state(next, Some(source(event.source)), event.follow, previewing);
                slices.state.change(|state| {
                    if next == VoicePhase::Listening {
                        state.error = None;
                    }
                    state.phase = next;
                    state.source = Some(source(event.source));
                    state.input = event.input;
                    state.follow = event.follow;
                    state.talking = event.talking;
                });
                if next == VoicePhase::Listening && was != VoicePhase::Listening {
                    self.pending = None;
                    slices.heard.put(VoiceHeard::default());
                }
            }
            Event::Level(level) => self.level(level.input, level.rms),
            Event::Partial(partial) => {
                let state = slices.state.get();
                if state.phase == VoicePhase::Listening
                    && state.follow
                    && !partial.text.trim().is_empty()
                    && !matches!(self.link.island.view(), VoiceIslandView::Listening { .. })
                {
                    self.link.island.set(VoiceIslandView::Listening {
                        source: state.source,
                    });
                }
                self.pending = Some(partial.text);
                if self.wrote.elapsed() >= HEARD_EVERY {
                    self.flush();
                }
            }
            Event::Heard(heard) => {
                self.pending = None;
                self.wrote = Instant::now();
                slices.heard.put(VoiceHeard {
                    partial: String::new(),
                    final_text: heard.heard.clone(),
                });
                if let Some(chat) = self.link.chat_session() {
                    chat.start_ahead(&heard);
                }
            }
            Event::Command(command) => {
                tracing::info!(intent = command.intent, "voice command");
                if command.source == voice_engine::Source::Wake {
                    self.link.wake_confirm.confirmed();
                }
                self.pending = None;
                self.wrote = Instant::now();
                slices.heard.put(VoiceHeard {
                    partial: String::new(),
                    final_text: command.heard.clone(),
                });
                if let Some(chat) = self.link.chat_session() {
                    chat.interrupt();
                    chat.keep_ahead(&command.id);
                }
                let exec = self
                    .link
                    .exec
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                match (&self.link.commands, exec.as_ref()) {
                    (Some(commands), _) => commands(&self.link, *command),
                    (None, Some(exec)) => exec.enqueue(*command),
                    (None, None) => self.link.send(Command::Done {
                        id: command.id,
                        outcome: Outcome {
                            ok: true,
                            ..Outcome::default()
                        },
                    }),
                }
            }
            Event::Error(error) => {
                let code = VoiceErrorCode::from_engine(error.code);
                self.link.island.failed(code);
                if code == VoiceErrorCode::TtsFailed {
                    self.link
                        .previewing
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .take();
                    slices.preview.put(VoicePreview::default());
                }
                slices.state.change(|state| {
                    state.error = Some(VoiceError {
                        code,
                        detail: error.detail,
                    });
                });
            }
            Event::Wake(_) => self.link.wake_confirm.heard(),
            Event::Previewing => {
                let playing = self
                    .link
                    .previewing
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .take();
                slices.preview.put(VoicePreview { playing });
            }
            Event::Previewed => {
                slices.preview.put(VoicePreview::default());
            }
            Event::Cancelled(turn) => {
                tracing::debug!("voice turn cancelled");
                if let Some(chat) = self.link.chat_session() {
                    chat.on_engine_cancelled(&turn.id);
                }
            }
            Event::Trouble(trouble) => tracing::warn!(%trouble, "voice trouble"),
            Event::Timed(timed) => tracing::info!("{timed}"),
            Event::Spoke(spoke) => tracing::info!("{spoke}"),
        }
    }

    fn flush(&mut self) {
        let Some(text) = self.pending.take() else {
            return;
        };
        self.wrote = Instant::now();
        self.link.slices.heard.change(|heard| heard.partial = text);
    }

    fn level(&mut self, input: String, rms: f32) {
        if !self.link.is_drawing() {
            return;
        }
        let slices = &self.link.slices;
        let shown = matches!(
            slices.state.get().phase,
            VoicePhase::Listening | VoicePhase::Speaking
        );
        let metering = self.link.meter.load(std::sync::atomic::Ordering::Relaxed);
        if !(shown || metering) || self.leveled.elapsed() < LEVEL_EVERY {
            return;
        }
        self.leveled = Instant::now();
        slices.level.emit(&VoiceLevel { input, rms });
    }
}

#[cfg(test)]
#[path = "pump_tests.rs"]
mod tests;
