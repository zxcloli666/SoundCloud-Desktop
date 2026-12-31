use std::num::NonZero;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{RecvTimeoutError, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rodio::mixer::Mixer;

use super::sink::{ClockHooks, DeviceSink, OutputTick};
use crate::clock::{BufferRecord, OutputFormat};
use crate::master::{Master, Render};

const TICK: Duration = Duration::from_millis(20);
const RATE: f64 = 44_100.0;
const MAX_CATCH_UP_FRAMES: u64 = 44_100 / 2;

#[derive(Clone, Copy, Debug)]
pub struct StepConfig {
    pub channels: u16,
    pub sample_rate: u32,
    pub buffer_frames: u32,
    pub latency_frames: u32,
    pub jitter_ms: u32,
}

pub enum Output {
    Device(DeviceSink),
    Silent {
        mixer: Mixer,
        voice: Mixer,
        format: OutputFormat,
        buffered: bool,
        buf_dur: f64,
        est_latency: f64,
        _stop: Sender<()>,
    },
}

impl Output {
    pub fn silent() -> Self {
        let (mixer, mut source) = rodio::mixer::mixer(rodio::nz!(2), rodio::nz!(44_100));
        let (voice, mut speech) = rodio::mixer::mixer(rodio::nz!(2), rodio::nz!(44_100));
        let (stop_tx, stop_rx) = std::sync::mpsc::channel::<()>();
        std::thread::Builder::new()
            .name("audio-silent-output".into())
            .spawn(move || {
                let started = Instant::now();
                let mut produced = 0u64;
                while stop_rx.recv_timeout(TICK) == Err(RecvTimeoutError::Timeout) {
                    let due = (started.elapsed().as_secs_f64() * RATE) as u64;
                    let frames = (due - produced).min(MAX_CATCH_UP_FRAMES);
                    produced = due;
                    for _ in 0..frames * 2 {
                        source.next();
                        speech.next();
                    }
                }
            })
            .ok();
        Output::Silent {
            mixer,
            voice,
            format: OutputFormat::SILENT,
            buffered: false,
            buf_dur: 0.0,
            est_latency: 0.0,
            _stop: stop_tx,
        }
    }

    pub fn stepping(step: StepConfig, master: Arc<Master>, hooks: ClockHooks) -> Self {
        let channels = NonZero::new(step.channels.max(1)).unwrap();
        let sample_rate = NonZero::new(step.sample_rate.max(1)).unwrap();
        let (mixer, music) = rodio::mixer::mixer(channels, sample_rate);
        let (voice, speech) = rodio::mixer::mixer(channels, sample_rate);
        let mut render = Render::new(master, music, speech);
        let lookahead_secs = render.lookahead_secs();
        let (stop_tx, stop_rx) = std::sync::mpsc::channel::<()>();
        let ch = usize::from(channels.get());
        let sr = sample_rate.get();
        let buf_frames = step.buffer_frames.max(1) as usize;
        let buf_dur = buf_frames as f64 / f64::from(sr);
        let nominal_latency = f64::from(step.latency_frames) / f64::from(sr);
        std::thread::Builder::new()
            .name("audio-stepping-output".into())
            .spawn(move || {
                let period = Duration::from_secs_f64(buf_dur);
                let mut grid_at = Instant::now();
                let mut buf = vec![0.0f32; buf_frames * ch];
                let mut rng: u32 = 0x9E37_79B9;
                loop {
                    grid_at += period;
                    let now = Instant::now();
                    if now > grid_at + Duration::from_secs(2) {
                        grid_at = now;
                    }
                    let jitter_offset_ms = if step.jitter_ms > 0 {
                        rng = rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        let span = i64::from(step.jitter_ms) * 2 + 1;
                        (i64::from(rng >> 16) % span) - i64::from(step.jitter_ms)
                    } else {
                        0
                    };
                    let wake_at = if jitter_offset_ms >= 0 {
                        grid_at + Duration::from_millis(jitter_offset_ms as u64)
                    } else {
                        grid_at
                            .checked_sub(Duration::from_millis((-jitter_offset_ms) as u64))
                            .unwrap_or(grid_at)
                    };
                    let wait = wake_at.saturating_duration_since(Instant::now());
                    if stop_rx.recv_timeout(wait) != Err(RecvTimeoutError::Timeout) {
                        return;
                    }
                    let mut cb_at = Instant::now();
                    let mut play_at = grid_at + Duration::from_secs_f64(nominal_latency);
                    let clock = &hooks.clock;
                    let active_before = clock.active_id.load(Ordering::Acquire);
                    let seek_seq_before = clock.seek_seq.load(Ordering::Acquire);
                    let source_before =
                        f64::from_bits(clock.source_pos_bits.load(Ordering::Relaxed));
                    let metrics = render.fill_measured(&mut buf, Some(&hooks.wav_tap));
                    let done_at = Instant::now();
                    hooks.stats.record_callback(
                        step.buffer_frames as u64,
                        done_at.saturating_duration_since(cb_at).as_micros() as u64,
                        metrics.peak_l,
                        metrics.peak_r,
                        metrics.limiter_gr_db,
                        metrics.clips,
                    );
                    if done_at > play_at {
                        grid_at += done_at.saturating_duration_since(play_at);
                        cb_at = done_at;
                        play_at = done_at;
                    }
                    let latency_secs = play_at.saturating_duration_since(cb_at).as_secs_f64();
                    let active_after = clock.active_id.load(Ordering::Acquire);
                    let seek_seq_after = clock.seek_seq.load(Ordering::Acquire);
                    let source_after =
                        f64::from_bits(clock.source_pos_bits.load(Ordering::Relaxed));
                    let seek_pos = f64::from_bits(clock.seek_pos_bits.load(Ordering::Relaxed));
                    let rate =
                        f64::from_bits(hooks.speed_bits.load(Ordering::Relaxed)).clamp(0.5, 2.0);
                    clock.record_buffer(BufferRecord {
                        cb_at,
                        latency_secs,
                        lookahead_secs,
                        buf_dur,
                        active_before,
                        active_after,
                        source_before,
                        source_after,
                        seek_seq_before,
                        seek_seq_after,
                        seek_pos,
                        rate,
                    });
                    if let Some(probe) = &hooks.probe {
                        let unix_ms = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map_or(0.0, |d| d.as_secs_f64() * 1000.0);
                        probe(OutputTick {
                            at: cb_at,
                            unix_ms,
                            latency_secs,
                            frames: buf_frames,
                            sample_rate: sr,
                            source_before,
                            source_after,
                        });
                    }
                }
            })
            .ok();
        Output::Silent {
            mixer,
            voice,
            format: OutputFormat {
                channels: channels.get(),
                sample_rate: sr,
            },
            buffered: true,
            buf_dur,
            est_latency: nominal_latency + lookahead_secs,
            _stop: stop_tx,
        }
    }

    pub fn mixer(&self) -> &Mixer {
        match self {
            Output::Device(sink) => sink.mixer(),
            Output::Silent { mixer, .. } => mixer,
        }
    }

    pub fn voice(&self) -> &Mixer {
        match self {
            Output::Device(sink) => sink.voice(),
            Output::Silent { voice, .. } => voice,
        }
    }

    pub fn format(&self) -> OutputFormat {
        match self {
            Output::Device(sink) => OutputFormat {
                channels: sink.config().channels,
                sample_rate: sink.config().sample_rate,
            },
            Output::Silent { format, .. } => *format,
        }
    }

    pub fn is_buffered(&self) -> bool {
        match self {
            Output::Device(_) => true,
            Output::Silent { buffered, .. } => *buffered,
        }
    }

    pub fn timing(&self) -> (f64, f64) {
        match self {
            Output::Device(sink) => {
                let cfg = sink.config();
                let frames = match cfg.buffer_size {
                    cpal::BufferSize::Fixed(n) => f64::from(n),
                    cpal::BufferSize::Default => f64::from(cfg.sample_rate) / 20.0,
                };
                let dur = frames / f64::from(cfg.sample_rate.max(1));
                (dur, dur + 0.0015)
            }
            Output::Silent {
                buf_dur,
                est_latency,
                ..
            } => (*buf_dur, *est_latency),
        }
    }

    pub fn is_silent(&self) -> bool {
        matches!(self, Output::Silent { .. })
    }
}
