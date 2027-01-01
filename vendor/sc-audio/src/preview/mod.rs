mod pending;
mod state;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

use serde::Deserialize;
use tokio::sync::broadcast;
use tokio::task;

use crate::analyser::AnalyserBuffer;
use crate::clock::OutputFormat;
use crate::decode::{
    ActiveSource, AnalysisCache, Input, StartAt, create_player, read_cached_gain,
    resolve_gain_checked,
};
use crate::engine::Core;
use crate::error::Error;
use crate::sound::Sound;
use state::MIN_STEP;

pub use state::{PreviewEvent, PreviewState, tick};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct PreviewRequest {
    pub volume: f64,
    #[serde(rename = "gen")]
    pub generation: u64,
    #[serde(default)]
    pub start_ms: u64,
    #[serde(default)]
    pub fade_in_ms: u64,
    #[serde(default)]
    pub crossfade_ms: u64,
    #[serde(default)]
    pub end_ms: Option<u64>,
    #[serde(default)]
    pub report: bool,
}

#[derive(Clone)]
pub struct Preview {
    core: Arc<Core>,
}

impl Preview {
    pub(crate) fn new(core: Arc<Core>) -> Self {
        Self { core }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<PreviewEvent> {
        self.core.preview_events.subscribe()
    }

    pub async fn play(&self, input: Input, request: PreviewRequest) -> Result<u64, Error> {
        self.play_track(input, request, None).await
    }

    pub async fn play_track(
        &self,
        input: Input,
        request: PreviewRequest,
        track: Option<&str>,
    ) -> Result<u64, Error> {
        let volume = request.volume;
        self.play_with_volume(input, request, track, || volume)
            .await
    }

    pub async fn play_with_volume(
        &self,
        input: Input,
        request: PreviewRequest,
        track: Option<&str>,
        volume: impl FnOnce() -> f64,
    ) -> Result<u64, Error> {
        let core = &self.core;
        let active = {
            let mut preview = core
                .preview
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if request.generation < preview.generation() {
                return Ok(0);
            }
            let Some(active) = preview.pending.begin(request.generation) else {
                return Ok(0);
            };
            active
        };
        let source = input.resolve().await?;

        let mixer = core.mixer.lock().unwrap().clone();
        let format = OutputFormat::unpack(core.output_format.load(Ordering::Relaxed));
        let sound = {
            let current = core.sound.lock().unwrap();
            Sound {
                eq: current.eq.clone(),
                eq_gen: current.eq_gen.clone(),
                ..Sound::new()
            }
        };

        let fade_in_ms = request.fade_in_ms.max(request.crossfade_ms);

        let start_ms = request.start_ms;
        let start_at = if start_ms > 0 {
            StartAt::BestEffort(Duration::from_millis(start_ms))
        } else {
            StartAt::Zero
        };
        let unity = Arc::new(AtomicU64::new(1.0f64.to_bits()));
        let normalize = track.is_some() && core.normalization_enabled.load(Ordering::Relaxed);
        let cache = core
            .cache_dir
            .clone()
            .zip(track)
            .map(|(dir, urn)| AnalysisCache::new(dir, urn.to_owned()));
        let weak = Arc::downgrade(&active);
        let built = task::spawn_blocking(move || {
            let current = || {
                weak.upgrade()
                    .is_some_and(|flag| flag.load(Ordering::Acquire))
            };
            let gain = match (&source, normalize) {
                (ActiveSource::Bytes(bytes), true) => {
                    resolve_gain_checked(bytes, cache.as_ref(), current)?
                }
                (ActiveSource::Stream(_), true) => {
                    cache.as_ref().and_then(read_cached_gain).unwrap_or(1.0)
                }
                (_, false) => 1.0,
            };
            if !current() {
                return Err(Error::Superseded);
            }
            let built = create_player(
                &source,
                &mixer,
                format,
                unity,
                0.0,
                Arc::new(AtomicU32::new(gain.to_bits())),
                true,
                sound,
                AnalyserBuffer::new(),
                start_at,
                false,
                None,
                Arc::new(AtomicBool::new(false)),
            )?;
            let started_ms = if built.seeked { start_ms } else { 0 };
            Ok::<_, Error>((built.player, built.stream, started_ms))
        })
        .await
        .map_err(|error| Error::Task(error.to_string()))?;
        let (player, stream, started_ms) = match built {
            Err(Error::Superseded) => return Ok(0),
            result => result?,
        };
        let target = (volume() as f32).clamp(0.0, 2.0);
        let initial = if fade_in_ms > 0 {
            MIN_STEP.min(target)
        } else {
            target
        };

        let mut preview = core
            .preview
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !active.load(Ordering::Acquire) {
            if let Some(stream) = stream {
                stream.shutdown();
            }
            player.stop();
            return Ok(0);
        }
        player.set_volume(initial);
        player.play();
        preview.start(player, &request, initial, target, started_ms);
        drop(preview);
        core.wake_supervisor();
        Ok(started_ms)
    }

    pub fn stop(&self, fade_ms: u64, generation: u64) {
        self.core.preview.lock().unwrap().stop(fade_ms, generation);
    }

    pub fn pause(&self, paused: bool, generation: u64) {
        self.core.preview.lock().unwrap().pause(paused, generation);
    }

    pub fn set_volume(&self, volume: f64) {
        self.core.preview.lock().unwrap().set_volume(volume);
    }

    pub fn position_ms(&self) -> Option<u64> {
        self.core.preview.lock().unwrap().position_ms()
    }
}
