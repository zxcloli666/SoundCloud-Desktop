use std::collections::VecDeque;
use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use rodio::Source;
use rodio::source::SeekError;
use signalsmith_stretch::Stretch;

use crate::types::{ChannelCount, SampleRate, frames_in};

const BLOCK: Duration = Duration::from_millis(10);
const FADE: Duration = Duration::from_millis(40);
const TONALITY_LIMIT_HZ: f32 = 8000.0;

fn block_frames(sample_rate: SampleRate) -> usize {
    frames_in(BLOCK, sample_rate).max(64)
}

fn is_unity(ratio: f32) -> bool {
    (ratio - 1.0).abs() < 1e-3
}

pub struct PitchSource<S: Source<Item = f32>> {
    source: S,
    ratio: Arc<AtomicU32>,
    channels: ChannelCount,
    sample_rate: SampleRate,
    span_len: usize,
    channel: usize,
    started: bool,
    shifter: Option<Shifter>,
}

impl<S: Source<Item = f32>> PitchSource<S> {
    pub fn new(source: S, ratio: Arc<AtomicU32>) -> Self {
        let channels = source.channels();
        let sample_rate = source.sample_rate();
        Self {
            source,
            ratio,
            channels,
            sample_rate,
            span_len: block_frames(sample_rate) * channels.get() as usize,
            channel: 0,
            started: false,
            shifter: None,
        }
    }

    fn ratio(&self) -> f32 {
        f32::from_bits(self.ratio.load(Ordering::Relaxed))
    }

    fn switch_mode(&mut self, ratio: f32) {
        if self.shifter.as_ref().is_some_and(Shifter::done) {
            self.shifter = None;
        }
        if self.shifter.is_none() && !is_unity(ratio) {
            let mix = if self.started { 0.0 } else { 1.0 };
            self.shifter = Some(Shifter::new(self.channels, self.sample_rate, mix));
        }
    }
}

impl<S: Source<Item = f32>> Iterator for PitchSource<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let ratio = self.ratio();
        if self.channel == 0 {
            self.switch_mode(ratio);
        }
        let sample = match self.shifter.as_mut() {
            Some(shifter) => shifter.next(&mut self.source, ratio)?,
            None => self.source.next()?,
        };
        self.channel = (self.channel + 1) % self.channels.get() as usize;
        self.started = true;
        Some(sample)
    }
}

impl<S: Source<Item = f32>> Source for PitchSource<S> {
    fn current_span_len(&self) -> Option<usize> {
        Some(self.span_len)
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
        self.source.try_seek(pos)?;
        let ratio = self.ratio();
        match self.shifter.as_mut() {
            Some(shifter) if !shifter.draining => {
                shifter.restart();
                for _ in 0..self.channel {
                    shifter.next(&mut self.source, ratio);
                }
            }
            Some(_) => {
                self.shifter = None;
                for _ in 0..self.channel {
                    self.source.next();
                }
            }
            None => {}
        }
        Ok(())
    }
}

struct Shifter {
    stretch: Stretch,
    channels: usize,
    block: usize,
    fade_step: f32,
    tonality_limit: f32,
    factor: f32,
    input: Vec<f32>,
    processed: Vec<f32>,
    raw: VecDeque<f32>,
    out: Vec<f32>,
    out_pos: usize,
    mix: f32,
    primed: bool,
    source_done: bool,
    draining: bool,
}

impl Shifter {
    fn new(channels: ChannelCount, sample_rate: SampleRate, mix: f32) -> Self {
        let count = channels.get() as usize;
        Self {
            stretch: Stretch::preset_default(count as u32, sample_rate.get()),
            channels: count,
            block: block_frames(sample_rate),
            fade_step: 1.0 / frames_in(FADE, sample_rate).max(1) as f32,
            tonality_limit: TONALITY_LIMIT_HZ / sample_rate.get() as f32,
            factor: 1.0,
            input: Vec::new(),
            processed: Vec::new(),
            raw: VecDeque::new(),
            out: Vec::new(),
            out_pos: 0,
            mix,
            primed: false,
            source_done: false,
            draining: false,
        }
    }

    fn done(&self) -> bool {
        self.draining && self.raw.is_empty() && self.out_pos == self.out.len()
    }

    fn restart(&mut self) {
        self.stretch.reset();
        self.raw.clear();
        self.out.clear();
        self.out_pos = 0;
        self.primed = false;
        self.source_done = false;
    }

    fn next<S: Source<Item = f32>>(&mut self, source: &mut S, ratio: f32) -> Option<f32> {
        if self.out_pos == self.out.len() {
            self.render(source, ratio);
            if self.out.is_empty() {
                return None;
            }
        }
        let sample = self.out[self.out_pos];
        self.out_pos += 1;
        Some(sample)
    }

    fn read<S: Source<Item = f32>>(&mut self, source: &mut S, frames: usize) {
        self.input.clear();
        for _ in 0..frames {
            let frame_start = self.raw.len();
            for _ in 0..self.channels {
                let sample = if self.source_done {
                    None
                } else {
                    source.next()
                };
                match sample {
                    Some(sample) => {
                        self.input.push(sample);
                        self.raw.push_back(sample);
                    }
                    None => {
                        self.source_done = true;
                        self.input.push(0.0);
                    }
                }
            }
            if self.source_done {
                self.raw.truncate(frame_start);
            }
        }
        self.processed.resize(self.input.len(), 0.0);
        self.stretch.process(&self.input, &mut self.processed);
    }

    fn render<S: Source<Item = f32>>(&mut self, source: &mut S, ratio: f32) {
        self.out.clear();
        self.out_pos = 0;
        if self.draining {
            let take = (self.block * self.channels).min(self.raw.len());
            self.out.extend(self.raw.drain(..take));
            return;
        }

        if ratio != self.factor {
            self.stretch
                .set_transpose_factor(ratio, Some(self.tonality_limit));
            self.factor = ratio;
        }
        if !self.primed {
            let delay = self.stretch.input_latency() + self.stretch.output_latency();
            self.read(source, delay);
            self.primed = true;
        }
        self.read(source, self.block);

        let channels = self.channels;
        let target = if is_unity(ratio) { 0.0 } else { 1.0 };
        let frames = self.block.min(self.raw.len() / channels);
        for frame in 0..frames {
            self.mix = if target > self.mix {
                (self.mix + self.fade_step).min(1.0)
            } else {
                (self.mix - self.fade_step).max(0.0)
            };
            let wet = (self.mix * FRAC_PI_2).sin().powi(2);
            for channel in 0..channels {
                let index = frame * channels + channel;
                let dry = self.raw[index];
                self.out.push(dry + (self.processed[index] - dry) * wet);
            }
        }
        self.raw.drain(..frames * channels);
        self.draining = target == 0.0 && self.mix == 0.0;
    }
}

#[cfg(test)]
mod tests;
