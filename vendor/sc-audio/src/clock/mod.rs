mod timeline;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use tokio::sync::Notify;

use timeline::{MAX_LATENCY_SECS, Timeline};

#[derive(Clone, Copy, Debug)]
pub struct ClockSample {
    pub pos: f64,
    pub at_ms: u64,
    pub playing: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct OutputFormat {
    pub channels: u16,
    pub sample_rate: u32,
}

impl OutputFormat {
    pub const SILENT: Self = Self {
        channels: 2,
        sample_rate: 44_100,
    };

    pub fn pack(self) -> u64 {
        (u64::from(self.channels) << 32) | u64::from(self.sample_rate)
    }

    pub fn unpack(bits: u64) -> Self {
        let channels = ((bits >> 32) as u16).max(1);
        let sample_rate = (bits as u32).max(1);
        Self {
            channels,
            sample_rate,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BufferRecord {
    pub cb_at: Instant,
    pub latency_secs: f64,
    pub lookahead_secs: f64,
    pub buf_dur: f64,
    pub active_before: u64,
    pub active_after: u64,
    pub source_before: f64,
    pub source_after: f64,
    pub seek_seq_before: u64,
    pub seek_seq_after: u64,
    pub seek_pos: f64,
    pub rate: f64,
}

pub struct AudioClock {
    pub active_id: AtomicU64,
    pub source_pos_bits: AtomicU64,
    pub seek_seq: AtomicU64,
    pub seek_pos_bits: AtomicU64,
    synced: Arc<Notify>,
    timeline: Mutex<Timeline>,
}

impl AudioClock {
    pub fn new() -> Self {
        Self {
            active_id: AtomicU64::new(0),
            source_pos_bits: AtomicU64::new(0.0f64.to_bits()),
            seek_seq: AtomicU64::new(0),
            seek_pos_bits: AtomicU64::new(0.0f64.to_bits()),
            synced: Arc::new(Notify::new()),
            timeline: Mutex::new(Timeline::new()),
        }
    }

    pub fn synced(&self) -> Arc<Notify> {
        self.synced.clone()
    }

    pub fn reset(&self, id: u64, start_pos: f64, paused: bool) {
        let pos = start_pos.max(0.0);
        let mut t = self.timeline.lock().unwrap();
        t.active_id = id;
        t.applied_seek_seq = self.seek_seq.load(Ordering::Acquire);
        t.paused = paused;
        t.floor = pos;
        t.frozen = pos;
        t.last_reported = pos;
        t.clear_segments();
        self.source_pos_bits.store(pos.to_bits(), Ordering::Relaxed);
        self.active_id.store(id, Ordering::Release);
    }

    pub fn clear(&self) {
        self.active_id.store(0, Ordering::Release);
        let mut t = self.timeline.lock().unwrap();
        t.active_id = 0;
        t.paused = true;
        t.floor = 0.0;
        t.frozen = 0.0;
        t.last_reported = 0.0;
        t.clear_segments();
    }

    pub fn on_seek(&self, id: u64, target: f64, seek_seq: u64) {
        let pos = target.max(0.0);
        let mut t = self.timeline.lock().unwrap();
        if t.active_id == id && t.applied_seek_seq < seek_seq {
            t.applied_seek_seq = seek_seq;
            t.floor = pos;
            t.frozen = pos;
            t.last_reported = pos;
            t.clear_segments();
        }
    }

    pub fn set_buffered(&self, buffered: bool, buf_dur: f64, latency: f64) {
        let mut t = self.timeline.lock().unwrap();
        t.buffered = buffered;
        if buffered {
            t.last_buf_dur = buf_dur.max(0.0);
            t.last_latency = latency.clamp(0.0, MAX_LATENCY_SECS);
        } else {
            t.last_latency = 0.0;
            t.last_buf_dur = 0.0;
            t.clear_segments();
        }
    }

    fn sync_seek(&self, t: &mut Timeline) {
        let seq = self.seek_seq.load(Ordering::Acquire);
        if seq != t.applied_seek_seq {
            t.applied_seek_seq = seq;
            let pos = f64::from_bits(self.seek_pos_bits.load(Ordering::Relaxed)).max(0.0);
            t.floor = pos;
            t.frozen = pos;
            t.last_reported = pos;
            t.clear_segments();
        }
    }

    pub fn set_paused(&self, paused: bool) {
        let mut t = self.timeline.lock().unwrap();
        self.sync_seek(&mut t);
        if paused && !t.paused {
            let cur = if t.buffered {
                t.audible_at(Instant::now())
            } else {
                self.raw_pos(&mut t)
            };
            t.frozen = cur;
            t.last_reported = cur;
            t.paused = true;
            t.clear_segments();
        } else if !paused && t.paused {
            t.paused = false;
            t.floor = t.frozen;
            t.last_reported = t.frozen;
            t.clear_segments();
        }
    }

    fn raw_pos(&self, t: &mut Timeline) -> f64 {
        self.sync_seek(t);
        if t.paused {
            return t.frozen;
        }
        let raw = f64::from_bits(self.source_pos_bits.load(Ordering::Relaxed)).max(0.0);
        let pos = raw.max(t.floor).max(t.last_reported);
        t.last_reported = pos;
        pos
    }

    pub fn record_buffer(&self, rec: BufferRecord) {
        let notify = self.timeline.lock().unwrap().record(rec);
        if notify {
            self.synced.notify_one();
        }
    }

    pub fn position(&self) -> f64 {
        let mut t = self.timeline.lock().unwrap();
        self.sync_seek(&mut t);
        if t.buffered {
            t.audible_at(Instant::now())
        } else {
            self.raw_pos(&mut t)
        }
    }

    pub fn sample(&self, playing: bool) -> ClockSample {
        let now = Instant::now();
        let now_unix = unix_ms();
        let mut t = self.timeline.lock().unwrap();
        self.sync_seek(&mut t);
        if !t.buffered {
            let pos = self.raw_pos(&mut t);
            return ClockSample {
                pos,
                at_ms: now_unix,
                playing,
            };
        }
        if !playing {
            let pos = t.audible_at(now);
            return ClockSample {
                pos,
                at_ms: now_unix,
                playing: false,
            };
        }
        if t.is_empty() {
            let wait_ms = ((t.last_latency + t.last_buf_dur) * 1000.0).round() as u64 + 250;
            return ClockSample {
                pos: t.floor.max(t.last_reported),
                at_ms: now_unix.saturating_add(wait_ms),
                playing: true,
            };
        }
        let first = t.get(0);
        if now < first.play_start {
            let wait_ms = first.play_start.duration_since(now).as_millis() as u64;
            return ClockSample {
                pos: t.floor.max(t.last_reported),
                at_ms: now_unix.saturating_add(wait_ms),
                playing: true,
            };
        }
        let pos = t.audible_at(now);
        ClockSample {
            pos,
            at_ms: now_unix,
            playing: true,
        }
    }

    pub fn latency_ms(&self) -> u64 {
        let t = self.timeline.lock().unwrap();
        ((t.last_latency + t.last_buf_dur) * 1000.0).round() as u64
    }
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}
