use std::time::{Duration, Instant};

use voice_speech::Event as Heard;

use crate::cut_short::cut_short;
use crate::event::{Source, State};
use crate::machine::{Core, Phase};

use super::capture::{Listen, capture_code};

impl Core {
    pub fn close(&mut self, mut listen: Listen) {
        if let Some(mut remote) = listen.remote.take() {
            remote.cancel();
        }
        drop(listen.session.take());
        if let Some(listener) = self.listener.as_mut() {
            listener.2.reset();
        }
        self.deps.output.reference(false);
    }

    pub fn finish_listen(&mut self) {
        if let Phase::Listening(listen) = &mut self.phase
            && listen.remote.is_some()
        {
            if listen.remote_ending.is_some() {
                return;
            }
            let remaining = std::mem::take(&mut listen.buffer);
            let ended = listen
                .remote
                .as_mut()
                .map(|remote| remote.push(&remaining, true));
            if let Some(Err(detail)) = ended {
                self.fail("server_stt_error", Some(detail));
                self.go_idle();
                return;
            }
            listen.session = None;
            listen.remote_ending =
                Some(Instant::now() + self.deps.timing.done.min(Duration::from_secs(5)));
            self.release_at = None;
            self.deps.output.reference(false);
            return;
        }
        let phase = std::mem::replace(&mut self.phase, Phase::Thinking(Instant::now()));
        let Phase::Listening(listen) = phase else {
            self.phase = phase;
            return;
        };
        let mut listen = *listen;
        self.release_at = None;
        let mut finals = std::mem::take(&mut listen.finals);
        let mut exact = None;
        if let Some((_, _, listener)) = self.listener.as_mut() {
            if !listen.buffer.is_empty() {
                for event in listener.push(&listen.buffer) {
                    if let Heard::Final(text) = event {
                        finals.push(text);
                    }
                }
                listen.said.extend_from_slice(&listen.buffer);
            }
            if let Some(Heard::Final(text)) = listener.finish() {
                finals.push(text);
            }
            if listen.speech_seen {
                exact = listener.exact(&listen.said);
            }
        }
        let for_ask = listen.for_ask;
        let woken = listen.woken;
        self.close(listen);
        let heard = finals.join(" ");
        let heard = heard.trim();
        let exact = exact.filter(|exact| !cut_short(exact, heard));
        let text = if woken {
            exact
                .as_deref()
                .and_then(|exact| self.addressed(exact, true))
                .or_else(|| self.addressed(heard, true))
        } else {
            exact.or_else(|| Some(heard.to_string()).filter(|text| !text.is_empty()))
        };
        let Some(text) = text else {
            self.go_idle();
            return;
        };
        if text.is_empty() {
            return self.listen(false);
        }
        if for_ask {
            self.spoken_answer(text);
        } else {
            self.think(text);
        }
    }

    pub fn listen_timeout(&mut self) {
        let (heard, followed, remote_ending) = match &self.phase {
            Phase::Listening(listen) => (
                listen.speech_seen,
                listen.window.is_some(),
                listen.remote_ending.is_some(),
            ),
            _ => (false, false, false),
        };
        if remote_ending {
            self.fail("server_stt_timeout", None);
            self.go_idle();
            return;
        }
        if heard {
            return self.finish_listen();
        }
        if followed {
            self.talking = false;
        }
        self.go_idle();
    }

    pub fn wind_down(&mut self) {
        match self.follow.take() {
            Some(window) => self.follow_up(window),
            None => self.go_idle(),
        }
    }

    fn follow_up(&mut self, window: Duration) {
        self.listen_with(false, Some(window));
    }

    pub fn reopen(&mut self, source: Source) -> bool {
        let Phase::Listening(listen) = &mut self.phase else {
            return false;
        };
        if listen.window.is_none() || listen.speech_seen {
            return false;
        }
        listen.window = None;
        listen.started = Instant::now();
        self.source = source;
        self.emit_state(State::Listening, self.last_input.clone());
        true
    }

    pub fn closed(&mut self, r#gen: u64) {
        if self.watching(r#gen) {
            return self.watch_lost();
        }
        let lost = match &mut self.phase {
            Phase::Listening(listen) if listen.r#gen == r#gen => {
                if listen.remote_ending.is_some() {
                    return;
                }
                listen.lost.take()
            }
            _ => return,
        };
        let detail = lost.as_ref().map(|e| e.detail.clone());
        let code = lost.as_ref().map(capture_code).unwrap_or("mic_lost");
        self.fail(code, detail);
        self.finish_listen();
    }
}
