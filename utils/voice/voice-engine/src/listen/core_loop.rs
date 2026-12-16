use std::time::Instant;

use voice_audio::Event as CaptureEvent;
use voice_speech::Event as Heard;

use crate::event::{Event, PartialEvent};
use crate::machine::{Core, Phase};
use crate::server::ListenEvent;

use super::capture::{CHUNK, REMOTE_CHUNK};

const HEARD_OUT: usize = CHUNK * 4;

impl Core {
    pub fn capture(&mut self, r#gen: u64, event: CaptureEvent) {
        if self.watching(r#gen) {
            return self.watched(event);
        }
        let Phase::Listening(listen) = &mut self.phase else {
            return;
        };
        if listen.r#gen != r#gen {
            return;
        }
        match event {
            CaptureEvent::Level { input, rms } => self.level(input, rms),
            CaptureEvent::Selected { input } => self.last_input = Some(input),
            CaptureEvent::Error(error) => listen.lost = Some(error),
            CaptureEvent::Frame { samples, .. } => {
                listen.buffer.extend_from_slice(&samples);
                if listen.remote.is_some() {
                    if listen.buffer.len() >= REMOTE_CHUNK {
                        self.hear_remote();
                    }
                } else if listen.buffer.len() >= CHUNK {
                    self.hear();
                }
            }
        }
    }

    fn hear_remote(&mut self) {
        let Phase::Listening(listen) = &mut self.phase else {
            return;
        };
        if listen.remote_ending.is_some() || listen.buffer.len() < REMOTE_CHUNK {
            return;
        }
        let chunk = std::mem::take(&mut listen.buffer);
        let Some(remote) = listen.remote.as_mut() else {
            return;
        };
        if let Err(detail) = remote.push(&chunk, false) {
            self.fail("server_stt_error", Some(detail));
            self.go_idle();
        }
    }

    pub fn remote_listen(&mut self, r#gen: u64, event: ListenEvent) {
        let Phase::Listening(listen) = &mut self.phase else {
            return;
        };
        if listen.r#gen != r#gen || listen.remote.is_none() {
            return;
        }
        match event {
            ListenEvent::Ready => {}
            ListenEvent::Partial(text) => {
                listen.speech_seen = true;
                self.emit(Event::Partial(PartialEvent { text }));
            }
            ListenEvent::SpeechEnd => {
                listen.speech_seen = true;
                let hold = self.config.activation.hold && self.source == crate::Source::Hotkey;
                let ends_itself = listen.for_ask || listen.window.is_some() || !hold;
                if ends_itself {
                    self.finish_listen();
                }
            }
            ListenEvent::Final(text) => {
                let phase = std::mem::replace(&mut self.phase, Phase::Thinking(Instant::now()));
                let Phase::Listening(mut listen) = phase else {
                    self.phase = phase;
                    return;
                };
                self.release_at = None;
                let for_ask = listen.for_ask;
                listen.remote = None;
                self.close(*listen);
                let text = text.trim().to_string();
                if text.is_empty() {
                    self.go_idle();
                    return;
                }
                if for_ask {
                    self.spoken_answer(text);
                } else {
                    self.think(text);
                }
            }
            ListenEvent::Error(detail) => {
                self.fail("server_stt_error", Some(detail));
                self.go_idle();
            }
        }
    }

    fn hear(&mut self) {
        let Phase::Listening(listen) = &mut self.phase else {
            return;
        };
        let Some((_, _, listener)) = self.listener.as_mut() else {
            return;
        };
        let heard = listener.push(&listen.buffer);
        let fell_quiet = listen.loudness.push(&listen.buffer);
        listen.said.extend_from_slice(&listen.buffer);
        listen.buffer.clear();
        if listener.in_speech() {
            listen.speech_seen = true;
            listen.quiet_since = None;
        }
        let hold = self.config.activation.hold && self.source == crate::Source::Hotkey;
        let ends_itself = listen.for_ask || listen.window.is_some() || !hold;
        let mut done = false;
        let mut partials = Vec::new();
        for event in heard {
            match event {
                Heard::Partial(text) => {
                    listen.speech_seen = true;
                    partials.push(text);
                }
                Heard::Final(text) => {
                    listen.speech_seen = true;
                    listen.finals.push(text);
                    done = ends_itself;
                }
            }
        }
        let fell_quiet = fell_quiet
            .filter(|_| ends_itself && listen.speech_seen && listen.quiet_since.is_none());
        for text in partials {
            self.emit(Event::Partial(PartialEvent { text }));
        }
        if done {
            self.phrase_ended();
        } else if let Some(end) = fell_quiet {
            self.finish_at(end);
        }
    }

    pub fn phrase_ended(&mut self) {
        let Phase::Listening(listen) = &mut self.phase else {
            return;
        };
        if listen.pause(&self.deps.timing).is_zero() {
            self.finish_listen();
        } else {
            listen.quiet_since = Some(Instant::now());
        }
    }

    fn finish_at(&mut self, end: usize) {
        let Phase::Listening(listen) = &mut self.phase else {
            return;
        };
        let Some((_, _, listener)) = self.listener.as_mut() else {
            return;
        };
        listener.reset();
        listen.buffer.clear();
        listen.finals.clear();
        let end = (end + HEARD_OUT).min(listen.said.len());
        for chunk in listen.said[..end].chunks(CHUNK) {
            for event in listener.push(chunk) {
                if let Heard::Final(text) = event {
                    listen.finals.push(text);
                }
            }
        }
        listen.said.truncate(end);
        self.finish_listen();
    }
}
