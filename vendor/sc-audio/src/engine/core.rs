use std::ops::Deref;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex};

use rodio::Player;
use rodio::mixer::Mixer;
use sc_audio_diag::{AudioStats, AudioTraceRing, WavTap};
use tokio::sync::broadcast;

use crate::analyser::{AnalyserBuffer, Spectrum};
use crate::clock::AudioClock;
use crate::crossfade::CrossfadeState;
use crate::decode::{ActiveSource, SeekControl, StreamHandle};
use crate::event::Event;
use crate::master::Master;
use crate::output::Command;
use crate::preview::{PreviewEvent, PreviewState};
use crate::silence::SilenceState;
use crate::sound::Sound;

pub const EVENT_BACKLOG: usize = 64;

pub struct Simulated {
    pub names: Vec<String>,
    pub default: String,
}

pub struct LivePlayer {
    pub player: Player,
    pub seek: SeekControl,
    pub id: u64,
    pub speed_bits: Arc<AtomicU64>,
    pub gain_bits: Arc<AtomicU32>,
    pub stream: Option<StreamHandle>,
}

#[derive(Clone)]
pub struct StagedCrossfade {
    pub sound: Sound,
    pub speed_bits: Arc<AtomicU64>,
}

impl LivePlayer {
    pub fn is_buffering(&self) -> bool {
        self.stream.as_ref().is_some_and(StreamHandle::is_buffering)
    }

    pub fn shutdown_stream(&self) {
        if let Some(stream) = &self.stream {
            stream.shutdown();
        }
    }
}

impl Deref for LivePlayer {
    type Target = Player;

    fn deref(&self) -> &Player {
        &self.player
    }
}

pub struct Core {
    pub player: Mutex<Option<LivePlayer>>,
    pub transport: Mutex<()>,
    pub player_seq: AtomicU64,
    pub audio_clock: Arc<AudioClock>,
    pub speed_bits: Arc<AtomicU64>,
    pub output_format: Arc<AtomicU64>,
    pub mixer: Arc<Mutex<Mixer>>,
    pub sound: Mutex<Sound>,
    pub staged_crossfade: Mutex<Option<StagedCrossfade>>,
    pub normalization_enabled: AtomicBool,
    pub normalization_gain: Mutex<f32>,
    pub volume: Mutex<f32>,
    pub has_track: AtomicBool,
    pub ended_notified: AtomicBool,
    pub suppress_ended_until_ms: AtomicU64,
    pub suppress_stall_until_ms: AtomicU64,
    pub device_error: Arc<AtomicBool>,
    pub device_reconnected: Arc<AtomicBool>,
    pub load_gen: AtomicU64,
    pub pending_load_cancel: Mutex<Option<Arc<AtomicBool>>>,
    pub commands: Sender<Command>,
    pub active_source: Mutex<Option<ActiveSource>>,
    pub duration: Mutex<Option<f64>>,
    pub follow_default_output: Arc<AtomicBool>,
    pub active_output: Arc<Mutex<Option<String>>>,
    pub last_known_default_output: Mutex<Option<String>>,
    pub ab_loop: Mutex<Option<(f64, f64)>>,
    pub silence: Mutex<SilenceState>,
    pub analyser: Arc<AnalyserBuffer>,
    pub spectrum: Arc<Spectrum>,
    pub preview: Mutex<PreviewState>,
    pub crossfade: Mutex<CrossfadeState>,
    pub master: Arc<Master>,
    pub events: broadcast::Sender<Event>,
    pub preview_events: broadcast::Sender<PreviewEvent>,
    pub cache_dir: Option<PathBuf>,
    pub silent: bool,
    pub simulated: Mutex<Option<Simulated>>,
    pub stats: Arc<AudioStats>,
    pub trace: Arc<AudioTraceRing>,
    pub wav_tap: Arc<WavTap>,
    pub wake: Arc<(Mutex<bool>, Condvar)>,
}

pub struct Parts {
    pub mixer: Arc<Mutex<Mixer>>,
    pub commands: Sender<Command>,
    pub events: broadcast::Sender<Event>,
    pub device_error: Arc<AtomicBool>,
    pub device_reconnected: Arc<AtomicBool>,
    pub follow_default_output: Arc<AtomicBool>,
    pub active_output: Arc<Mutex<Option<String>>>,
    pub master: Arc<Master>,
    pub audio_clock: Arc<AudioClock>,
    pub speed_bits: Arc<AtomicU64>,
    pub output_format: Arc<AtomicU64>,
    pub cache_dir: Option<PathBuf>,
    pub silent: bool,
    pub stats: Arc<AudioStats>,
    pub trace: Arc<AudioTraceRing>,
    pub wav_tap: Arc<WavTap>,
    pub wake: Arc<(Mutex<bool>, Condvar)>,
}

impl Core {
    pub fn new(parts: Parts) -> Self {
        let analyser = AnalyserBuffer::new();
        Self {
            player: Mutex::new(None),
            transport: Mutex::new(()),
            player_seq: AtomicU64::new(0),
            audio_clock: parts.audio_clock,
            speed_bits: parts.speed_bits,
            output_format: parts.output_format,
            mixer: parts.mixer,
            sound: Mutex::new(Sound::new()),
            staged_crossfade: Mutex::new(None),
            normalization_enabled: AtomicBool::new(true),
            normalization_gain: Mutex::new(1.0),
            volume: Mutex::new(0.25),
            has_track: AtomicBool::new(false),
            ended_notified: AtomicBool::new(false),
            suppress_ended_until_ms: AtomicU64::new(0),
            suppress_stall_until_ms: AtomicU64::new(0),
            device_error: parts.device_error,
            device_reconnected: parts.device_reconnected,
            load_gen: AtomicU64::new(0),
            pending_load_cancel: Mutex::new(None),
            commands: parts.commands,
            active_source: Mutex::new(None),
            duration: Mutex::new(None),
            follow_default_output: parts.follow_default_output,
            active_output: parts.active_output,
            last_known_default_output: Mutex::new(None),
            ab_loop: Mutex::new(None),
            silence: Mutex::new(SilenceState::default()),
            spectrum: Spectrum::new(analyser.clone()),
            analyser,
            preview: Mutex::new(PreviewState::default()),
            crossfade: Mutex::new(CrossfadeState::default()),
            master: parts.master,
            events: parts.events,
            preview_events: broadcast::channel(EVENT_BACKLOG).0,
            cache_dir: parts.cache_dir,
            silent: parts.silent,
            simulated: Mutex::new(None),
            stats: parts.stats,
            trace: parts.trace,
            wav_tap: parts.wav_tap,
            wake: parts.wake,
        }
    }

    pub fn wake_supervisor(&self) {
        let (lock, cvar) = &*self.wake;
        if let Ok(mut woken) = lock.lock() {
            *woken = true;
            cvar.notify_one();
        }
    }

    pub fn emit(&self, event: Event) {
        self.events.send(event).ok();
    }

    pub fn cancel_pending_load(&self) {
        if let Some(cancel) = self.pending_load_cancel.lock().unwrap().take() {
            cancel.store(true, Ordering::Release);
        }
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        self.cancel_pending_load();
        if let Some(player) = self.player.lock().unwrap().take() {
            player.shutdown_stream();
        }
        self.commands.send(Command::Shutdown).ok();
        self.wake_supervisor();
    }
}
