use std::path::PathBuf;

use voice_audio::{EchoMode, Event as CaptureEvent, ListenMode, Purpose, Request};
use voice_speech::{ExactKind, Listener, Options};

use crate::config::{Echo, Language, ListenMode as Mode};
use crate::hotwords;
use crate::machine::Core;
use crate::models;

use super::capture::{capture_code, forward, take_events};

const THREADS: i32 = 2;
const EXACT_THREADS: i32 = 4;

impl Core {
    pub fn request(&self, purpose: Purpose) -> Request {
        let output = self
            .deps
            .output
            .device()
            .or_else(|| {
                self.deps
                    .devices
                    .outputs
                    .iter()
                    .find(|d| d.default)
                    .map(|d| d.id.clone())
            })
            .and_then(|id| self.deps.devices.output_info(&id, false));
        Request {
            purpose,
            mode: match self.config.listen.mode {
                Mode::Chosen => ListenMode::Chosen,
                Mode::WhereISpeak => ListenMode::WhereISpeak,
                Mode::Everywhere => ListenMode::Everywhere,
            },
            chosen: self.config.listen.devices.clone(),
            echo: match self.config.echo {
                Echo::Auto => EchoMode::Auto,
                Echo::On => EchoMode::On,
                Echo::Off => EchoMode::Off,
            },
            noise_suppression: false,
            output,
        }
    }

    pub(super) fn listener_models(&self) -> Option<(PathBuf, PathBuf)> {
        let store = &self.deps.store;
        let (asr_id, _) = models::asr(self.config.language);
        Some((
            models::dir(store, models::VAD)?,
            models::dir(store, asr_id)?,
        ))
    }

    fn exact_model(&self) -> Option<(PathBuf, ExactKind)> {
        let (id, kind) = models::exact(self.config.language);
        models::dir(&self.deps.store, id).map(|dir| (dir, kind))
    }

    pub fn ensure_listener(&mut self) -> Result<(), &'static str> {
        let (asr_id, model) = models::asr(self.config.language);
        let Some((vad, asr)) = self.listener_models() else {
            return Err("no_models");
        };
        let boosts = &self.config.boosts;
        let said: Vec<String> = boosts
            .spoken
            .iter()
            .chain(&boosts.artists)
            .cloned()
            .collect();
        let (names, hotwords_score, exact_hotwords_score) = match self.config.language {
            Language::Ru => (
                hotwords::russian(&said),
                hotwords::RUSSIAN_SCORE,
                hotwords::RUSSIAN_EXACT_SCORE,
            ),
            Language::En => (
                hotwords::english(&said),
                hotwords::ENGLISH_SCORE,
                hotwords::ENGLISH_EXACT_SCORE,
            ),
        };
        let mut hotwords = if self.config.activation.wake.on {
            self.ear().hints()
        } else {
            Vec::new()
        };
        hotwords.extend(names);
        let cached = self
            .listener
            .as_ref()
            .is_some_and(|(id, words, _)| id == asr_id && *words == hotwords);
        if cached {
            return Ok(());
        }
        self.listener = None;
        let mut options = Options {
            vad_model: vad.join("silero_vad.onnx"),
            asr_dir: asr,
            model,
            threads: THREADS,
            hotwords: hotwords.clone(),
            hotwords_score,
            exact: self.exact_model(),
            exact_hotwords_score,
            exact_threads: EXACT_THREADS,
        };
        let listener = Listener::open(&options).or_else(|_| {
            options.hotwords.clear();
            Listener::open(&options)
        });
        match listener {
            Ok(listener) => {
                self.listener = Some((asr_id.to_string(), hotwords, listener));
                Ok(())
            }
            Err(_) => Err("asr_failed"),
        }
    }

    pub fn set_meter(&mut self, on: bool) {
        self.meter = None;
        if !on {
            return;
        }
        let request = self.request(Purpose::Meter);
        match self.deps.capture.start(&request, &self.deps.devices) {
            Ok(mut session) => {
                let r#gen = self.next_gen();
                forward(take_events(&mut session), self.inbox.clone(), r#gen, true);
                self.meter = Some((r#gen, session));
            }
            Err(error) => self.fail(capture_code(&error), Some(error.detail)),
        }
    }

    pub fn meter_event(&mut self, r#gen: u64, event: CaptureEvent) {
        if self.meter.as_ref().map(|(g, _)| *g) != Some(r#gen) {
            return;
        }
        match event {
            CaptureEvent::Level { input, rms } => self.level(input, rms),
            CaptureEvent::Error(error) => self.fail(capture_code(&error), Some(error.detail)),
            _ => {}
        }
    }
}
