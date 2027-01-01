use std::time::{Duration, Instant};

use super::BufferRecord;

const MAX_SEGMENTS: usize = 32;
pub(super) const MAX_LATENCY_SECS: f64 = 1.0;

#[derive(Clone, Copy, Debug)]
pub(super) struct Segment {
    pub play_start: Instant,
    pub play_end: Instant,
    pub s_start: f64,
    pub s_end: f64,
}

pub(super) struct Timeline {
    pub active_id: u64,
    pub applied_seek_seq: u64,
    pub buffered: bool,
    pub paused: bool,
    pub floor: f64,
    pub frozen: f64,
    pub last_reported: f64,
    pub last_latency: f64,
    pub last_buf_dur: f64,
    segments: [Option<Segment>; MAX_SEGMENTS],
    head: usize,
    len: usize,
}

impl Timeline {
    pub fn new() -> Self {
        Self {
            active_id: 0,
            applied_seek_seq: 0,
            buffered: false,
            paused: true,
            floor: 0.0,
            frozen: 0.0,
            last_reported: 0.0,
            last_latency: 0.0,
            last_buf_dur: 0.0,
            segments: [None; MAX_SEGMENTS],
            head: 0,
            len: 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn clear_segments(&mut self) {
        self.head = 0;
        self.len = 0;
    }

    pub fn push(&mut self, seg: Segment) {
        if self.len < MAX_SEGMENTS {
            let slot = (self.head + self.len) % MAX_SEGMENTS;
            self.segments[slot] = Some(seg);
            self.len += 1;
        } else {
            self.segments[self.head] = Some(seg);
            self.head = (self.head + 1) % MAX_SEGMENTS;
        }
    }

    pub fn get(&self, index: usize) -> Segment {
        self.segments[(self.head + index) % MAX_SEGMENTS].unwrap()
    }

    pub fn record(&mut self, rec: BufferRecord) -> bool {
        let latency = rec.latency_secs.clamp(0.0, MAX_LATENCY_SECS);
        let lookahead = rec.lookahead_secs.max(0.0);
        self.last_latency = latency + lookahead;
        if rec.buf_dur > 0.0 {
            self.last_buf_dur = rec.buf_dur;
        }
        if rec.active_after == 0 || rec.active_after != self.active_id || self.paused {
            return false;
        }
        let seek_changed = rec.seek_seq_after != self.applied_seek_seq;
        let seeked = seek_changed || rec.seek_seq_before != rec.seek_seq_after;
        let swapped = rec.active_before != rec.active_after;
        if seek_changed {
            self.applied_seek_seq = rec.seek_seq_after;
            let floor = rec.seek_pos.max(0.0);
            self.floor = floor;
            self.frozen = floor;
            self.last_reported = floor;
            self.clear_segments();
        }
        let s0 = if seeked {
            rec.seek_pos.max(0.0)
        } else if swapped {
            self.floor
        } else {
            rec.source_before.max(0.0)
        };
        let s1 = rec.source_after.max(s0);
        let advanced = s1 - s0;
        if advanced <= 1e-9 || rec.buf_dur <= 0.0 {
            return false;
        }
        let first = self.len == 0;
        let rate = rec.rate.max(0.01);
        let full_advance = rec.buf_dur * rate;
        let delay = latency + lookahead;
        let play_end = rec.cb_at + Duration::from_secs_f64(delay + rec.buf_dur);
        let play_start = if (seeked || swapped || first) && advanced < full_advance * 0.99 {
            let active_dur = (advanced / rate).clamp(1e-6, rec.buf_dur);
            play_end
                .checked_sub(Duration::from_secs_f64(active_dur))
                .unwrap_or(rec.cb_at + Duration::from_secs_f64(delay))
        } else {
            rec.cb_at + Duration::from_secs_f64(delay)
        };
        self.push(Segment {
            play_start,
            play_end,
            s_start: s0,
            s_end: s1,
        });
        first
    }

    pub fn audible_at(&mut self, now: Instant) -> f64 {
        if self.paused {
            return self.frozen;
        }
        if self.len == 0 {
            return self.floor.max(self.last_reported);
        }
        let first = self.get(0);
        if now <= first.play_start {
            return self.floor.max(self.last_reported);
        }
        let mut raw = None;
        for i in 0..self.len {
            let seg = self.get(i);
            if now <= seg.play_end {
                let pos = if now <= seg.play_start {
                    if i > 0 {
                        let prev = self.get(i - 1);
                        let gap = seg
                            .play_start
                            .saturating_duration_since(prev.play_end)
                            .as_secs_f64();
                        let into = now.saturating_duration_since(prev.play_end).as_secs_f64();
                        let frac = if gap > 0.0 {
                            (into / gap).clamp(0.0, 1.0)
                        } else {
                            1.0
                        };
                        prev.s_end + (seg.s_start - prev.s_end) * frac
                    } else {
                        seg.s_start
                    }
                } else {
                    let dur = seg
                        .play_end
                        .saturating_duration_since(seg.play_start)
                        .as_secs_f64();
                    let into = now.saturating_duration_since(seg.play_start).as_secs_f64();
                    let frac = if dur > 0.0 {
                        (into / dur).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    seg.s_start + (seg.s_end - seg.s_start) * frac
                };
                raw = Some(pos);
                break;
            }
        }
        let pos = match raw {
            Some(pos) => pos,
            None => self.get(self.len - 1).s_end,
        };
        let clamped = pos.max(self.floor).max(self.last_reported);
        self.last_reported = clamped;
        clamped
    }
}
