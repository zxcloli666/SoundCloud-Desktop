use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use crate::event::{Event, State};
use crate::machine::{Core, Msg, Phase};
use crate::server::Server;
use crate::speech::Speech;
use crate::stream::Stream;
use crate::tts::{Piece, Source};
use crate::{models, voices};

use super::reply::Reply;

pub(super) const SPEECH_INPUT: &str = "speech";
const GRACE: Duration = Duration::from_secs(3);

pub(super) fn wait(ended: Receiver<()>, inbox: Sender<Msg>, msg: Msg) {
    let _ = std::thread::Builder::new()
        .name("voice-spoken".into())
        .spawn(move || {
            let _ = ended.recv();
            let _ = inbox.send(msg);
        });
}

impl Core {
    pub fn say(&mut self, text: String) -> bool {
        self.line(text, None)
    }

    pub fn say_in(&mut self, turn: &str, text: String) -> bool {
        self.line(text, Some(turn))
    }

    fn line(&mut self, text: String, turn: Option<&str>) -> bool {
        let fresh = self.reply.is_none();
        if fresh {
            let Some(source) = self.voice() else {
                return false;
            };
            self.reply = Some(Reply::new(source, &self.config));
        }
        let r#gen = self.next_gen();
        let timing = self.deps.timing;
        let Some(reply) = self.reply.as_mut().filter(|reply| !reply.broken) else {
            return false;
        };
        let until = Instant::now() + reply.patience(&timing);
        let say = reply.line(r#gen, text, until, turn);
        if fresh {
            self.tts.say(say);
        } else {
            self.tts.then(say);
        }
        true
    }

    fn voice(&self) -> Option<Source> {
        let voice = voices::find(&self.config.speak.voice);
        let local = self.local_voice(voice);
        match self.server(voice) {
            Some(server) => models::server(voice, server, local),
            None => local,
        }
    }

    fn local_voice(&self, voice: &voices::Voice) -> Option<Source> {
        if let Some(given) = &self.deps.voice {
            return Some(Source::Given(given.clone()));
        }
        models::source(&self.deps.store, voice)
    }

    fn server(&self, voice: &voices::Voice) -> Option<Arc<dyn Server>> {
        let server = self.deps.server.clone()?;
        models::on_server(&self.config, voice).then_some(server)
    }

    pub fn warm_voice(&self) {
        if !self.config.speak.replies {
            return;
        }
        let voice = voices::find(&self.config.speak.voice);
        if let voices::Kind::Qwen {
            speaker, manner, ..
        } = voice.kind
            && self.server(voice).is_none()
            && let Some(paths) = models::qwen(&self.deps.store, voice)
        {
            self.tts.warm(paths, speaker, manner);
        }
    }

    pub fn synthesized(&mut self, r#gen: u64, piece: Piece) {
        if let Piece::Trouble(trouble) = piece {
            return self.emit(Event::Trouble(trouble));
        }
        let now = Instant::now();
        let timing = self.deps.timing;
        let Some(reply) = self.reply.as_mut() else {
            return;
        };
        let until = now + reply.patience(&timing);
        if reply.lines.front().map(|line| line.r#gen) != Some(r#gen) {
            return;
        }
        match piece {
            Piece::Audio { rate, samples } => {
                reply.until = Some(until);
                if reply.take(rate, samples, now) {
                    self.play_line(now);
                }
            }
            Piece::End => {
                self.play_line(now);
                if let Some(reply) = self.reply.as_mut() {
                    reply.ended();
                    reply.until = (!reply.lines.is_empty()).then_some(until);
                }
                self.rest(now);
            }
            Piece::Failed(error) => self.mute(error, now),
            Piece::Again => reply.until = Some(until),
            Piece::Trouble(_) => {}
        }
    }

    fn play_line(&mut self, now: Instant) {
        let Some(draft) = self.reply.as_mut().and_then(Reply::draft) else {
            return;
        };
        let silent = self.reply.as_ref().is_some_and(|r| r.speech.is_none());
        if silent && let Err(error) = self.open_speech(draft.rate, now) {
            return self.mute(error, now);
        }
        if let Some(speech) = self.reply.as_mut().and_then(|r| r.speech.as_mut()) {
            let waited = speech.starved(now);
            speech.take(draft.after(waited), now);
        }
    }

    fn open_speech(&mut self, rate: u32, now: Instant) -> Result<(), String> {
        let (feed, stream) = Stream::open(rate);
        let r#gen = self.next_gen();
        let ended = self.route(stream)?;
        wait(ended, self.inbox.clone(), Msg::Spoken(r#gen));
        self.deps.output.duck(self.config.duck);
        if let Some(reply) = self.reply.as_mut() {
            reply.speech = Some(Speech::new(r#gen, rate, feed, now));
            reply.first = Some(now.saturating_duration_since(reply.asked));
        }
        self.emit_state(State::Speaking, None);
        Ok(())
    }

    fn mute(&mut self, error: String, now: Instant) {
        self.fail("tts_failed", Some(error));
        self.tts.forget();
        if let Some(reply) = self.reply.as_mut() {
            reply.lines.clear();
            reply.broken = true;
            reply.until = None;
        }
        self.rest(now);
    }

    pub fn rest(&mut self, now: Instant) {
        if self.running() {
            return;
        }
        let Some(reply) = self.reply.as_mut().filter(|r| r.lines.is_empty()) else {
            return;
        };
        let last = reply.last_sound();
        match reply.speech.as_mut() {
            Some(speech) if speech.open() => {
                if !last.is_empty() {
                    speech.take(last, now);
                }
                speech.close();
                reply.until = Some(speech.dry().max(now) + GRACE);
            }
            Some(_) => {}
            None => {
                self.reply = None;
                self.unspoken();
            }
        }
    }

    pub fn settle(&mut self) {
        if self.reply.is_none() {
            return self.wind_down();
        }
        self.phase = Phase::Speaking;
        self.rest(Instant::now());
    }

    fn unspoken(&mut self) {
        if matches!(self.phase, Phase::Speaking) {
            self.wind_down();
        }
    }
}
