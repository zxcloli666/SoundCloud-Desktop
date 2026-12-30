use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rodio::Source;
use rodio::source::SeekError;

use crate::types::{ChannelCount, SampleRate};

mod bands;
mod spectrum;

pub use bands::NUM_BINS;
pub use spectrum::{Frame, Spectrum};

pub const FFT_SIZE: usize = 1024;
const RING_CAPACITY: usize = 4096;

pub struct AnalyserBuffer {
    samples: Mutex<VecDeque<f32>>,
    pub sample_rate: AtomicU32,
    owner: AtomicU64,
    pub enabled: AtomicBool,
}

impl AnalyserBuffer {
    #[cfg(test)]
    pub fn samples_len(&self) -> usize {
        self.samples.lock().unwrap().len()
    }

    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            samples: Mutex::new(VecDeque::with_capacity(RING_CAPACITY)),
            sample_rate: AtomicU32::new(44_100),
            owner: AtomicU64::new(0),
            enabled: AtomicBool::new(false),
        })
    }
}

pub struct AnalyserSource<S: Source<Item = f32>> {
    source: S,
    buffer: Arc<AnalyserBuffer>,
    channels: ChannelCount,
    sample_rate: SampleRate,
    cur_channel: u16,
    accum: f32,
    id: u64,
}

impl<S: Source<Item = f32>> AnalyserSource<S> {
    pub fn new(source: S, buffer: Arc<AnalyserBuffer>) -> Self {
        let channels = source.channels();
        let sample_rate = source.sample_rate();
        buffer
            .sample_rate
            .store(sample_rate.get(), Ordering::Relaxed);
        let id = buffer.owner.fetch_add(1, Ordering::Relaxed) + 1;
        Self {
            source,
            buffer,
            channels,
            sample_rate,
            cur_channel: 0,
            accum: 0.0,
            id,
        }
    }
}

impl<S: Source<Item = f32>> Iterator for AnalyserSource<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let sample = self.source.next()?;
        self.accum += sample;
        self.cur_channel += 1;

        if self.cur_channel >= self.channels.get() {
            let mono = self.accum / self.channels.get() as f32;
            self.cur_channel = 0;
            self.accum = 0.0;

            if self.buffer.owner.load(Ordering::Relaxed) != self.id {
                return Some(sample);
            }
            if self.buffer.enabled.load(Ordering::Relaxed)
                && let Ok(mut q) = self.buffer.samples.try_lock()
            {
                if q.len() >= RING_CAPACITY {
                    let drop_n = q.len() - RING_CAPACITY + 1;
                    q.drain(0..drop_n);
                }
                q.push_back(mono);
            }
        }
        Some(sample)
    }
}

impl<S: Source<Item = f32>> Source for AnalyserSource<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.source.current_span_len()
    }
    fn channels(&self) -> ChannelCount {
        self.channels
    }
    fn sample_rate(&self) -> SampleRate {
        self.sample_rate
    }
    fn total_duration(&self) -> Option<Duration> {
        self.source.total_duration()
    }
    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.source.try_seek(pos)
    }
}
