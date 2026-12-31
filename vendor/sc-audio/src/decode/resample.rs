use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use rodio::Source;
use rodio::source::SeekError;

use crate::clock::{AudioClock, OutputFormat};
use crate::types::{ChannelCount, SampleRate};
use sc_dsp::sinc::{CENTER_OFFSET, HALF_TAPS, SincTable, TAPS};

const BUF_CAP: usize = 256;

#[derive(Clone)]
pub struct SourceTracker {
    pub id: u64,
    pub clock: Arc<AudioClock>,
    pub start_secs: f64,
}

pub struct ResampleSource<S: Source<Item = f32>> {
    source: S,
    src_ch: usize,
    src_sr: f64,
    dst_ch: ChannelCount,
    dst_sr: SampleRate,
    same_rate: bool,
    speed_bits: Arc<AtomicU64>,
    tracker: Option<SourceTracker>,
    buffering: Option<Arc<AtomicBool>>,
    base_secs: f64,
    frames: u64,
    phase: f64,
    hist: Vec<f32>,
    center: usize,
    filled: usize,
    valid_end: usize,
    src_eof: bool,
    down_table: Option<(u32, Arc<SincTable>)>,
    out: Vec<f32>,
    out_ch: usize,
    ended: bool,
}

impl<S: Source<Item = f32>> ResampleSource<S> {
    pub fn new(
        source: S,
        format: OutputFormat,
        speed_bits: Arc<AtomicU64>,
        tracker: Option<SourceTracker>,
    ) -> Self {
        Self::with_buffering(source, format, speed_bits, tracker, None)
    }

    pub fn with_buffering(
        source: S,
        format: OutputFormat,
        speed_bits: Arc<AtomicU64>,
        tracker: Option<SourceTracker>,
        buffering: Option<Arc<AtomicBool>>,
    ) -> Self {
        let src_ch = source.channels().get() as usize;
        let src_sr_u32 = source.sample_rate().get();
        let src_sr = f64::from(src_sr_u32);
        let dst_ch = ChannelCount::new(format.channels.max(1)).unwrap();
        let dst_sr = SampleRate::new(format.sample_rate.max(1)).unwrap();
        let base_secs = tracker.as_ref().map_or(0.0, |t| t.start_secs);
        let same_rate = src_sr_u32 == dst_sr.get();
        let rate = f64::from_bits(speed_bits.load(Ordering::Relaxed)).clamp(0.5, 2.0);
        let step = (src_sr / f64::from(dst_sr.get())) * rate;
        let mut down_table = None;
        if !same_rate || (rate - 1.0).abs() >= 1e-6 {
            if step <= 1.000_001 {
                let _ = SincTable::upsample();
            } else {
                let _ = SincTable::downsample_cached(&mut down_table, step);
            }
        }
        Self {
            source,
            src_ch,
            src_sr,
            dst_ch,
            dst_sr,
            same_rate,
            speed_bits,
            tracker,
            buffering,
            base_secs,
            frames: 0,
            phase: 0.0,
            hist: vec![0.0; src_ch * BUF_CAP],
            center: CENTER_OFFSET,
            filled: CENTER_OFFSET,
            valid_end: CENTER_OFFSET,
            src_eof: false,
            down_table,
            out: vec![0.0; dst_ch.get() as usize],
            out_ch: 0,
            ended: false,
        }
    }

    #[inline]
    fn is_buffering(&self) -> bool {
        self.buffering
            .as_ref()
            .is_some_and(|flag| flag.load(Ordering::Acquire))
    }

    fn compact(&mut self) {
        let shift = self.center - CENTER_OFFSET;
        if shift == 0 {
            return;
        }
        let keep = self.filled.saturating_sub(shift);
        for c in 0..self.src_ch {
            let base = c * BUF_CAP;
            self.hist
                .copy_within(base + shift..base + shift + keep, base);
        }
        self.center = CENTER_OFFSET;
        self.filled = keep;
        self.valid_end = self.valid_end.saturating_sub(shift);
    }

    fn ensure_ahead(&mut self, ahead: usize) -> bool {
        if self.center + ahead + 1 > BUF_CAP {
            self.compact();
        }
        let target = self.center + ahead + 1;
        while self.filled < target {
            if !self.src_eof {
                if self.is_buffering() {
                    return false;
                }
                if let Some(first) = self.source.next() {
                    let idx = self.filled;
                    self.hist[idx] = first;
                    for c in 1..self.src_ch {
                        self.hist[c * BUF_CAP + idx] = self.source.next().unwrap_or(0.0);
                    }
                    if self.is_buffering() {
                        return false;
                    }
                    self.filled += 1;
                    self.valid_end = self.filled;
                    continue;
                }
                self.src_eof = true;
            }
            let idx = self.filled;
            for c in 0..self.src_ch {
                self.hist[c * BUF_CAP + idx] = 0.0;
            }
            self.filled += 1;
        }
        true
    }

    fn publish_pos(&self) {
        if let Some(tracker) = &self.tracker
            && tracker.clock.active_id.load(Ordering::Relaxed) == tracker.id
        {
            let pos = self.base_secs + (self.frames as f64 + self.phase) / self.src_sr;
            tracker
                .clock
                .source_pos_bits
                .store(pos.to_bits(), Ordering::Relaxed);
        }
    }

    fn render_next_frame(&mut self) -> bool {
        if self.is_buffering() {
            self.out.fill(0.0);
            return true;
        }
        let rate = f64::from_bits(self.speed_bits.load(Ordering::Relaxed)).clamp(0.5, 2.0);
        let passthrough = self.same_rate && (rate - 1.0).abs() < 1e-6 && self.phase < 1e-6;
        if passthrough {
            if !self.ensure_ahead(0) {
                self.out.fill(0.0);
                return true;
            }
            if self.center >= self.valid_end {
                self.ended = true;
                return false;
            }
            let idx = self.center;
            write_channels(&mut self.out, self.src_ch, |c| self.hist[c * BUF_CAP + idx]);
            self.center += 1;
            self.frames += 1;
            self.phase = 0.0;
            if self.center >= self.valid_end && self.src_eof {
                self.ended = true;
            }
            self.publish_pos();
            return true;
        }

        if !self.ensure_ahead(HALF_TAPS) {
            self.out.fill(0.0);
            return true;
        }
        if self.center >= self.valid_end {
            self.ended = true;
            return false;
        }
        let step = (self.src_sr / f64::from(self.dst_sr.get())) * rate;
        let start = self.center - CENTER_OFFSET;
        let phase = self.phase;
        let src_ch = self.src_ch;
        let table = if step <= 1.000_001 {
            SincTable::upsample().as_ref()
        } else {
            SincTable::downsample_cached(&mut self.down_table, step)
        };
        if src_ch == 2 && self.out.len() == 2 {
            let (l, r) = table.convolve_stereo(
                &self.hist[start..start + TAPS],
                &self.hist[BUF_CAP + start..BUF_CAP + start + TAPS],
                phase,
            );
            self.out[0] = l;
            self.out[1] = r;
        } else {
            let mut samples = [0.0f32; 8];
            for (c, slot) in samples.iter_mut().enumerate().take(src_ch.min(8)) {
                let base = c * BUF_CAP + start;
                *slot = table.convolve(&self.hist[base..base + TAPS], phase);
            }
            write_channels(&mut self.out, src_ch, |c| samples[c]);
        }

        self.phase += step;
        let whole = self.phase.floor() as usize;
        if whole > 0 {
            self.phase -= whole as f64;
            self.center += whole;
            self.frames += whole as u64;
        }
        if self.center >= self.valid_end && self.src_eof {
            self.ended = true;
        }
        self.publish_pos();
        true
    }
}

#[inline]
fn write_channels(out: &mut [f32], src_ch: usize, mut sample_at: impl FnMut(usize) -> f32) {
    let dst_ch = out.len();
    if src_ch == dst_ch {
        for (c, slot) in out.iter_mut().enumerate() {
            *slot = sample_at(c);
        }
    } else if src_ch == 1 {
        out.fill(sample_at(0));
    } else if dst_ch == 1 {
        let mut sum = 0.0;
        for c in 0..src_ch {
            sum += sample_at(c);
        }
        out[0] = sum / src_ch as f32;
    } else {
        let keep = src_ch.min(dst_ch);
        for (c, slot) in out.iter_mut().enumerate().take(keep) {
            *slot = sample_at(c);
        }
        out[keep..].fill(0.0);
    }
}

impl<S: Source<Item = f32>> Iterator for ResampleSource<S> {
    type Item = f32;

    #[inline]
    fn next(&mut self) -> Option<f32> {
        if self.out_ch == 0 && (self.ended || !self.render_next_frame()) {
            return None;
        }
        let sample = self.out[self.out_ch];
        self.out_ch += 1;
        if self.out_ch >= self.out.len() {
            self.out_ch = 0;
        }
        Some(sample)
    }
}

impl<S: Source<Item = f32>> Source for ResampleSource<S> {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.dst_ch
    }

    fn sample_rate(&self) -> SampleRate {
        self.dst_sr
    }

    fn total_duration(&self) -> Option<Duration> {
        self.source.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.source.try_seek(pos)?;
        self.base_secs = pos.as_secs_f64();
        self.frames = 0;
        self.phase = 0.0;
        self.hist.fill(0.0);
        self.center = CENTER_OFFSET;
        self.filled = CENTER_OFFSET;
        self.valid_end = CENTER_OFFSET;
        self.src_eof = false;
        self.out_ch = 0;
        self.ended = false;
        if let Some(tracker) = &self.tracker
            && tracker.clock.active_id.load(Ordering::Relaxed) == tracker.id
        {
            let bits = self.base_secs.to_bits();
            tracker.clock.seek_pos_bits.store(bits, Ordering::Relaxed);
            tracker.clock.source_pos_bits.store(bits, Ordering::Relaxed);
            tracker.clock.seek_seq.fetch_add(1, Ordering::Release);
        }
        Ok(())
    }
}
