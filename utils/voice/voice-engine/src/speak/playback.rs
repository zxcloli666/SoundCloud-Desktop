use std::sync::mpsc::Receiver;
use std::time::Instant;

use voice_audio::OutputInfo;
use voice_audio::routing::same_physical;

use crate::clip::Clip;
use crate::config::SpeakMode;
use crate::event::Event;
use crate::machine::{Core, Msg, Phase};
use crate::speaker;
use crate::stream::Stream;

use super::core_loop::{SPEECH_INPUT, wait};
use super::reply::Reply;

impl Core {
    pub fn audible(&self) -> bool {
        self.reply.as_ref().is_some_and(|r| r.speech.is_some())
    }

    pub fn speaking(&self, now: Instant) -> bool {
        self.reply.as_ref().is_some_and(|reply| reply.busy(now))
    }

    pub fn speech_deadline(&self) -> Option<Instant> {
        self.reply.as_ref().and_then(Reply::deadline)
    }

    pub fn hush(&mut self) {
        self.deps.output.hush();
        if let Some(playing) = self.playing.take() {
            playing.stop();
        }
        if self.preview.take().is_some() {
            self.emit(Event::Previewed);
        }
        if self.reply.take().is_some() {
            self.tts.forget();
        }
    }

    pub fn hush_turn(&mut self, turn: &str) {
        let spoken = |reply: &Reply| reply.turn.as_deref() == Some(turn);
        if self.reply.as_ref().is_some_and(spoken) {
            self.end_reply();
        }
    }

    fn end_reply(&mut self) {
        let spoke = self.audible();
        self.drop_reply();
        if matches!(self.phase, Phase::Speaking) {
            self.wind_down();
        } else if spoke {
            self.emit_state(self.state(), None);
        }
    }

    pub fn drop_reply(&mut self) {
        if self.audible() {
            self.hush();
        }
        if self.reply.take().is_some() {
            self.tts.forget();
        }
    }

    pub(super) fn route(&mut self, stream: Stream) -> Result<Receiver<()>, String> {
        let device = match self.config.speak.mode {
            SpeakMode::WithMusic => None,
            SpeakMode::Device => Some(self.config.speak.device.clone()),
            SpeakMode::WhereIListen => self.paired_output().map(Some),
        };
        match device {
            None => self.deps.output.speak(stream),
            Some(device) => {
                let (playing, ended) = speaker::play(device, stream)?;
                self.playing = Some(playing);
                Ok(ended)
            }
        }
    }

    fn paired_output(&self) -> Option<String> {
        let input = self.deps.devices.input(self.last_input.as_deref()?)?;
        self.deps
            .devices
            .outputs
            .iter()
            .find(|output| {
                let info = OutputInfo {
                    name: output.name.clone(),
                    transport: output.transport,
                    headphones: false,
                    group: output.group.clone(),
                };
                same_physical(input, &info)
            })
            .map(|output| output.id.clone())
    }

    pub fn spoken(&mut self, r#gen: u64) {
        let speech = self.reply.as_ref().and_then(|r| r.speech.as_ref());
        if speech.is_none_or(|speech| speech.r#gen != r#gen) {
            return;
        }
        self.playing = None;
        self.level(SPEECH_INPUT.into(), 0.0);
        let reply = self.reply.take();
        if reply.as_ref().is_some_and(|r| !r.lines.is_empty()) {
            self.tts.forget();
        }
        if let Some(spoke) = reply.as_ref().and_then(Reply::spoke) {
            self.emit(Event::Spoke(spoke));
        }
        if matches!(self.phase, Phase::Speaking) {
            self.wind_down();
        } else {
            self.emit_state(self.state(), None);
        }
    }

    pub fn speech_tick(&mut self, now: Instant) {
        let Some(reply) = self.reply.as_mut() else {
            return;
        };
        if reply.until.is_some_and(|until| now >= until) {
            return self.end_reply();
        }
        let level = reply.speech.as_mut().and_then(|speech| speech.level(now));
        if let Some(rms) = level {
            self.level(SPEECH_INPUT.into(), rms);
        }
    }

    pub fn play_preview(&mut self, wav: &[u8]) {
        let clip = match Clip::from_wav(wav) {
            Ok(clip) => clip,
            Err(error) => return self.fail("tts_failed", Some(error)),
        };
        if self.preview.is_some() {
            self.hush();
        }
        let r#gen = self.next_gen();
        match self.route(Stream::from(clip)) {
            Ok(ended) => {
                wait(ended, self.inbox.clone(), Msg::Previewed(r#gen));
                self.preview = Some(r#gen);
                self.emit(Event::Previewing);
            }
            Err(error) => self.fail("tts_failed", Some(error)),
        }
    }
}
