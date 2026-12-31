use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use rodio::Player;
use tokio::task;

use super::Engine;
use super::clock::now_ms;
use super::core::{LivePlayer, StagedCrossfade};
use super::deferred::spawn_stream_completion;
use crate::clock::OutputFormat;
use crate::crossfade::{self, Crossfade};
use crate::decode::{
    ActiveSource, AnalysisCache, BuiltPlayer, Input, SeekControl, SourceTracker, StartAt,
    StreamHandle, create_player, read_cached_gain, resolve_gain_checked,
};
use crate::error::Error;
use crate::event::Event;
use crate::silence;
use crate::sound::Sound;

const ENDED_SUPPRESS_MS: u64 = 1200;
const STALL_SUPPRESS_MS: u64 = 4_000;

#[derive(Clone, Debug, Default)]
pub struct LoadOptions {
    pub start_paused: bool,
    pub cache_key: Option<String>,
    pub crossfade: Option<Crossfade>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loaded {
    pub duration: Option<f64>,
}

struct Built {
    id: u64,
    player: Player,
    seek: SeekControl,
    duration: Option<f64>,
    speed_bits: Arc<AtomicU64>,
    gain: f32,
    gain_bits: Arc<AtomicU32>,
    stream: Option<StreamHandle>,
    start_secs: f64,
    needs_deferred_gain: bool,
}

struct BuildArgs<'a> {
    generation: u64,
    source: &'a ActiveSource,
    volume: f32,
    cache: Option<&'a AnalysisCache>,
    sound: Sound,
    speed_bits: Arc<AtomicU64>,
    start_at: StartAt,
}

pub(super) struct SwapArgs {
    pub(super) expected_id: u64,
    pub(super) next_id: u64,
    pub(super) speed_bits: Arc<AtomicU64>,
    pub(super) gain_bits: Arc<AtomicU32>,
    pub(super) next: BuiltPlayer,
    pub(super) volume: f32,
    pub(super) anchor: f64,
}

impl Engine {
    pub fn prepare_crossfade(&self) {
        let _ = self.ensure_staged_crossfade();
    }

    fn ensure_staged_crossfade(&self) -> StagedCrossfade {
        let mut slot = self.core.staged_crossfade.lock().unwrap();
        if let Some(staged) = slot.as_ref() {
            return staged.clone();
        }
        let sound = Sound::new();
        sound.copy_from(&self.core.sound.lock().unwrap());
        let rate_bits = self.core.speed_bits.load(Ordering::Relaxed);
        let staged = StagedCrossfade {
            sound,
            speed_bits: Arc::new(AtomicU64::new(rate_bits)),
        };
        *slot = Some(staged.clone());
        staged
    }

    pub fn cancel_crossfade_prepare(&self) {
        self.flush_staged_crossfade();
    }

    pub(super) fn flush_staged_crossfade(&self) {
        let Some(staged) = self.core.staged_crossfade.lock().unwrap().take() else {
            return;
        };
        self.core.sound.lock().unwrap().copy_from(&staged.sound);
        let bits = staged.speed_bits.load(Ordering::Relaxed);
        self.core.speed_bits.store(bits, Ordering::Relaxed);
        if let Some(player) = self.core.player.lock().unwrap().as_ref() {
            player.speed_bits.store(bits, Ordering::Relaxed);
        }
    }

    pub async fn load(&self, input: Input, options: LoadOptions) -> Result<Loaded, Error> {
        self.load_at(input, options, StartAt::Zero).await
    }

    pub async fn load_at(
        &self,
        input: Input,
        options: LoadOptions,
        start_at: StartAt,
    ) -> Result<Loaded, Error> {
        let core = &self.core;
        let started = std::time::Instant::now();
        let generation = core.load_gen.fetch_add(1, Ordering::Relaxed) + 1;
        core.trace
            .push(sc_audio_diag::TraceKind::LoadStart, generation, 0);
        tracing::debug!(
            generation,
            start_paused = options.start_paused,
            "audio load started"
        );
        core.cancel_pending_load();
        let source = match input.resolve().await {
            Ok(source) => source,
            Err(error) => {
                if self.ensure_current(generation).is_ok() {
                    self.flush_staged_crossfade();
                }
                return Err(error);
            }
        };
        self.ensure_current(generation)?;

        let crossfade = options.crossfade.filter(|_| core.is_audible());
        if crossfade.is_none() {
            self.stop_current_player();
        }

        let cache = self.analysis_cache(options.cache_key);
        let (sound, speed_bits, volume) = match crossfade {
            Some(_) => {
                let staged = self.ensure_staged_crossfade();
                (staged.sound, staged.speed_bits, 0.0)
            }
            None => {
                self.flush_staged_crossfade();
                let sound = core.sound.lock().unwrap().clone();
                let rate_bits = core.speed_bits.load(Ordering::Relaxed);
                let speed_bits = Arc::new(AtomicU64::new(rate_bits));
                (sound, speed_bits, *core.volume.lock().unwrap())
            }
        };
        let built = match self
            .build(BuildArgs {
                generation,
                source: &source,
                volume,
                cache: cache.as_ref(),
                sound: sound.clone(),
                speed_bits: speed_bits.clone(),
                start_at,
            })
            .await
        {
            Ok(built) => built,
            Err(error) => {
                if crossfade.is_some() && self.ensure_current(generation).is_ok() {
                    self.flush_staged_crossfade();
                }
                return Err(error);
            }
        };
        if let Err(error) = self.ensure_current(generation) {
            if let Some(stream) = &built.stream {
                stream.shutdown();
            }
            built.player.stop();
            return Err(error);
        }

        let duration = built.duration;
        let needs_deferred_gain = built.needs_deferred_gain;
        let promote_sound = crossfade.map(|_| sound);
        let previous = self.commit(
            source.clone(),
            built,
            cache.clone(),
            volume,
            options.start_paused,
            promote_sound,
        );
        match (previous, crossfade) {
            (Some(previous), Some(crossfade)) => {
                previous.seek.cancel();
                crossfade::begin(core, previous.player, crossfade);
            }
            (Some(previous), None) => {
                previous.seek.cancel();
                previous.shutdown_stream();
                previous.player.stop();
            }
            _ => {}
        }
        match &source {
            ActiveSource::Bytes(_) => silence::scan(core),
            ActiveSource::Stream(stream) => {
                spawn_stream_completion(
                    core,
                    generation,
                    stream.as_ref(),
                    cache,
                    needs_deferred_gain,
                );
            }
        }

        let elapsed_ms = started.elapsed().as_millis() as u64;
        core.stats.set_load_ms(elapsed_ms);
        core.trace
            .push(sc_audio_diag::TraceKind::LoadDone, generation, elapsed_ms);
        core.wake_supervisor();
        tracing::debug!(generation, elapsed_ms, ?duration, "audio load completed");
        core.emit(Event::Loaded { duration });
        if !options.start_paused {
            core.emit(Event::Playing);
        }
        Ok(Loaded { duration })
    }

    fn ensure_current(&self, generation: u64) -> Result<(), Error> {
        match self.core.load_gen.load(Ordering::Relaxed) == generation {
            true => Ok(()),
            false => Err(Error::Superseded),
        }
    }

    fn analysis_cache(&self, key: Option<String>) -> Option<AnalysisCache> {
        Some(AnalysisCache::new(self.core.cache_dir.clone()?, key?))
    }

    async fn build(&self, args: BuildArgs<'_>) -> Result<Built, Error> {
        let BuildArgs {
            generation,
            source,
            volume,
            cache,
            sound,
            speed_bits,
            start_at,
        } = args;
        let core = &self.core;
        let weak = Arc::downgrade(core);
        let source = source.clone();
        let cache = cache.cloned();
        let mixer = core.mixer.lock().unwrap().clone();
        let format = OutputFormat::unpack(core.output_format.load(Ordering::Acquire));
        let analyser = core.analyser.clone();
        let normalize = core.normalization_enabled.load(Ordering::Relaxed);
        let id = core.player_seq.fetch_add(1, Ordering::Relaxed) + 1;
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut slot = core.pending_load_cancel.lock().unwrap();
            if core.load_gen.load(Ordering::Relaxed) != generation {
                return Err(Error::Superseded);
            }
            *slot = Some(cancel.clone());
        }
        let tracker = SourceTracker {
            id,
            clock: core.audio_clock.clone(),
            start_secs: 0.0,
        };
        let cancel_for_clear = cancel.clone();
        let result = task::spawn_blocking(move || {
            let still_current = || {
                weak.upgrade()
                    .is_some_and(|core| core.load_gen.load(Ordering::Relaxed) == generation)
            };
            let (gain, needs_deferred_gain) = match (&source, normalize) {
                (ActiveSource::Bytes(bytes), true) => (
                    resolve_gain_checked(bytes, cache.as_ref(), still_current)?,
                    false,
                ),
                (ActiveSource::Stream(_), true) => {
                    match cache.as_ref().and_then(read_cached_gain) {
                        Some(cached) => (cached, false),
                        None => (1.0, true),
                    }
                }
                (_, false) => (1.0, false),
            };
            if !still_current() {
                return Err(Error::Superseded);
            }
            let gain_bits = Arc::new(AtomicU32::new(gain.to_bits()));
            let built = create_player(
                &source,
                &mixer,
                format,
                speed_bits.clone(),
                volume,
                gain_bits.clone(),
                true,
                sound,
                analyser,
                start_at,
                true,
                Some(tracker),
                cancel,
            )?;
            let start_secs = match (built.seeked, start_at) {
                (true, StartAt::Required(pos) | StartAt::BestEffort(pos)) => pos.as_secs_f64(),
                _ => 0.0,
            };
            Ok(Built {
                id,
                player: built.player,
                seek: built.seek,
                duration: built.duration,
                speed_bits,
                gain,
                gain_bits,
                stream: built.stream,
                start_secs,
                needs_deferred_gain,
            })
        })
        .await
        .map_err(|error| Error::Task(error.to_string()))?;

        let mut slot = core.pending_load_cancel.lock().unwrap();
        if slot
            .as_ref()
            .is_some_and(|cur| Arc::ptr_eq(cur, &cancel_for_clear))
        {
            *slot = None;
        }
        result
    }

    fn commit(
        &self,
        source: ActiveSource,
        built: Built,
        cache: Option<AnalysisCache>,
        volume: f32,
        start_paused: bool,
        promote_sound: Option<Sound>,
    ) -> Option<LivePlayer> {
        let core = &self.core;
        let speed_bits = built.speed_bits.clone();
        let mut slot = core.player.lock().unwrap();
        built.player.set_volume(volume);
        let id = built.id;
        core.audio_clock.reset(id, built.start_secs, start_paused);
        if !start_paused {
            built.player.play();
        }
        let previous = slot.replace(LivePlayer {
            player: built.player,
            seek: built.seek,
            id,
            speed_bits: built.speed_bits,
            gain_bits: built.gain_bits,
            stream: built.stream,
        });
        if let Some(sound) = promote_sound {
            let mut staged_slot = core.staged_crossfade.lock().unwrap();
            *core.sound.lock().unwrap() = sound;
            core.speed_bits
                .store(speed_bits.load(Ordering::Relaxed), Ordering::Relaxed);
            *staged_slot = None;
        }
        drop(slot);
        *core.active_source.lock().unwrap() = Some(source);
        *core.normalization_gain.lock().unwrap() = built.gain;
        *core.duration.lock().unwrap() = built.duration;
        core.silence.lock().unwrap().start_track(cache);
        core.has_track.store(true, Ordering::Relaxed);
        core.ended_notified.store(false, Ordering::Relaxed);
        core.device_error.store(false, Ordering::Relaxed);
        previous
    }

    pub(super) fn suppress_ended(&self) {
        self.core
            .suppress_ended_until_ms
            .store(now_ms() + ENDED_SUPPRESS_MS, Ordering::Relaxed);
    }

    pub(super) fn suppress_stall(&self) {
        self.core
            .suppress_stall_until_ms
            .store(now_ms() + STALL_SUPPRESS_MS, Ordering::Relaxed);
    }

    pub(super) fn stop_current_player(&self) {
        self.suppress_ended();
        self.flush_staged_crossfade();
        crossfade::finish(&self.core);
        if let Some(old) = self.core.player.lock().unwrap().take() {
            old.seek.cancel();
            old.shutdown_stream();
            old.player.stop();
        }
    }

    pub(super) fn paused_player(
        &self,
        source: &ActiveSource,
        volume: f32,
        start_at: StartAt,
    ) -> Result<(u64, Arc<AtomicU64>, Arc<AtomicU32>, BuiltPlayer), Error> {
        let core = &self.core;
        let mixer = core.mixer.lock().unwrap().clone();
        let format = OutputFormat::unpack(core.output_format.load(Ordering::Acquire));
        let speed_bits = Arc::new(AtomicU64::new(core.speed_bits.load(Ordering::Relaxed)));
        let sound = core.sound.lock().unwrap().clone();
        let gain = match core.normalization_enabled.load(Ordering::Relaxed) {
            true => *core.normalization_gain.lock().unwrap(),
            false => 1.0,
        };
        let gain_bits = Arc::new(AtomicU32::new(gain.to_bits()));
        let id = core.player_seq.fetch_add(1, Ordering::Relaxed) + 1;
        let tracker = SourceTracker {
            id,
            clock: core.audio_clock.clone(),
            start_secs: 0.0,
        };
        let built = create_player(
            source,
            &mixer,
            format,
            speed_bits.clone(),
            volume,
            gain_bits.clone(),
            true,
            sound,
            core.analyser.clone(),
            start_at,
            false,
            Some(tracker),
            Arc::new(AtomicBool::new(false)),
        )?;
        Ok((id, speed_bits, gain_bits, built))
    }

    pub(super) fn swap_player(&self, args: SwapArgs) -> bool {
        let SwapArgs {
            expected_id,
            next_id,
            speed_bits,
            gain_bits,
            next,
            volume,
            anchor,
        } = args;
        let mut slot = self.core.player.lock().unwrap();
        if !slot.as_ref().is_some_and(|old| old.id == expected_id) {
            drop(slot);
            if let Some(stream) = &next.stream {
                stream.shutdown();
            }
            next.player.stop();
            return false;
        }
        let old = slot.take().unwrap();
        let was_paused = old.is_paused();
        old.seek.cancel();
        old.shutdown_stream();
        old.player.stop();
        next.player.set_volume(volume);
        self.core.audio_clock.reset(next_id, anchor, was_paused);
        if !was_paused {
            next.player.play();
        }
        *slot = Some(LivePlayer {
            player: next.player,
            seek: next.seek,
            id: next_id,
            speed_bits,
            gain_bits,
            stream: next.stream,
        });
        true
    }
}
