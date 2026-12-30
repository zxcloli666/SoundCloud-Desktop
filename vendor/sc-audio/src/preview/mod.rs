mod state;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

use serde::Deserialize;
use tokio::sync::broadcast;
use tokio::task;

use crate::analyser::AnalyserBuffer;
use crate::clock::OutputFormat;
use crate::decode::{Input, StartAt, create_player};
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
        let core = &self.core;
        if request.generation < core.preview.lock().unwrap().generation() {
            return Ok(0);
        }
        let source = input.resolve().await?;

        let mixer = core.mixer.lock().unwrap().clone();
        let format = OutputFormat::unpack(core.output_format.load(Ordering::Relaxed));
        let sound = Sound {
            eq: core.sound.lock().unwrap().eq.clone(),
            ..Sound::new()
        };
        let target = (request.volume as f32).clamp(0.0, 2.0);
        let fade_in_ms = request.fade_in_ms.max(request.crossfade_ms);
        let initial = if fade_in_ms > 0 { MIN_STEP } else { target };
        let start_ms = request.start_ms;
        let start_at = if start_ms > 0 {
            StartAt::BestEffort(Duration::from_millis(start_ms))
        } else {
            StartAt::Zero
        };
        let unity = Arc::new(AtomicU64::new(1.0f64.to_bits()));
        let unity_gain = Arc::new(AtomicU32::new(1.0f32.to_bits()));
        let (player, stream, started_ms) = task::spawn_blocking(move || {
            let built = create_player(
                &source,
                &mixer,
                format,
                unity,
                initial,
                unity_gain,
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
        .map_err(|error| Error::Task(error.to_string()))??;

        let mut preview = core.preview.lock().unwrap();
        if request.generation < preview.generation() {
            if let Some(stream) = stream {
                stream.shutdown();
            }
            player.stop();
            return Ok(0);
        }
        player.play();
        preview.start(player, &request, initial, target, started_ms);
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
