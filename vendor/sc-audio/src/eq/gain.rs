use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use rodio::Source;
use rodio::source::SeekError;

use crate::types::{ChannelCount, SampleRate, frames_in};

const RAMP: Duration = Duration::from_millis(50);

pub struct GainSource<S: Source<Item = f32>> {
    source: S,
    target_bits: Arc<AtomicU32>,
    channels: usize,
    channel: usize,
    current: f32,
    target: f32,
    step: f32,
    ramp_frames: usize,
    ramp_left: usize,
}

impl<S: Source<Item = f32>> GainSource<S> {
    pub fn new(source: S, gain: f32) -> Self {
        Self::with_shared(source, Arc::new(AtomicU32::new(gain.to_bits())))
    }

    pub fn with_shared(source: S, target_bits: Arc<AtomicU32>) -> Self {
        let channels = source.channels().get() as usize;
        let ramp_frames = frames_in(RAMP, source.sample_rate()).max(1);
        let initial = f32::from_bits(target_bits.load(Ordering::Relaxed));
        Self {
            source,
            target_bits,
            channels,
            channel: 0,
            current: initial,
            target: initial,
            step: 0.0,
            ramp_frames,
            ramp_left: 0,
        }
    }

    fn advance_frame(&mut self) {
        let next_target = f32::from_bits(self.target_bits.load(Ordering::Relaxed));
        if (next_target - self.target).abs() > 1e-6 {
            self.target = next_target;
            self.step = (self.target - self.current) / self.ramp_frames as f32;
            self.ramp_left = self.ramp_frames;
        }
        if self.ramp_left > 0 {
            self.ramp_left -= 1;
            if self.ramp_left == 0 {
                self.current = self.target;
            } else {
                self.current += self.step;
            }
        }
    }
}

impl<S: Source<Item = f32>> Iterator for GainSource<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let sample = self.source.next()?;
        if self.channel == 0 {
            self.advance_frame();
        }
        self.channel = (self.channel + 1) % self.channels;
        Some(sample * self.current)
    }
}

impl<S: Source<Item = f32>> Source for GainSource<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.source.current_span_len()
    }

    fn channels(&self) -> ChannelCount {
        self.source.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.source.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.source.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.source.try_seek(pos)?;
        self.channel = 0;
        Ok(())
    }
}
