mod chain;
mod convolver;
mod impulse;
mod pan;
mod params;
mod reverb;
mod shelf;
#[cfg(test)]
mod tests;

use std::sync::Arc;
use std::time::Duration;

use rodio::Source;
use rodio::source::SeekError;

use crate::decode::TransportState;
use chain::Chain;
pub use params::{DEFAULT_WARMTH, EffectsParams, Settings};

type ChannelCount = std::num::NonZero<u16>;
type SampleRate = std::num::NonZero<u32>;

const PAUSE_FADE_SECS: f32 = 0.008;
const RELEASE_DECAY_SECS: f32 = 0.003;
const SILENCE_FLOOR: f32 = 1e-6;

struct TransportGate {
    state: TransportState,
    seen_seek_gen: u64,
    gain: f32,
    fade_step: f32,
    release_decay: f32,
    last: (f32, f32),
}

impl TransportGate {
    fn new(state: TransportState, sample_rate: u32) -> Self {
        let rate = (sample_rate as f32).max(1.0);
        let seen_seek_gen = state.seek_gen();
        Self {
            state,
            seen_seek_gen,
            gain: 1.0,
            fade_step: 1.0 / (PAUSE_FADE_SECS * rate).max(1.0),
            release_decay: (-1.0 / (RELEASE_DECAY_SECS * rate)).exp(),
            last: (0.0, 0.0),
        }
    }

    fn apply(&mut self, left: f32, right: f32, chain: &mut Chain) -> (f32, f32) {
        let seek_gen = self.state.seek_gen();
        if seek_gen != self.seen_seek_gen {
            self.seen_seek_gen = seek_gen;
            self.last = (0.0, 0.0);
            chain.reset();
        }
        if self.state.is_paused() {
            self.gain = (self.gain - self.fade_step).max(0.0);
            if left == 0.0 && right == 0.0 {
                let l = decay(self.last.0 * self.release_decay);
                let r = decay(self.last.1 * self.release_decay);
                self.last = (l, r);
                return self.last;
            }
            let out = (left * self.gain, right * self.gain);
            self.last = out;
            return out;
        }
        if self.gain < 1.0 {
            self.gain = (self.gain + self.fade_step).min(1.0);
            let out = (left * self.gain, right * self.gain);
            self.last = out;
            return out;
        }
        self.last = (left, right);
        (left, right)
    }
}

fn decay(value: f32) -> f32 {
    if value.abs() < SILENCE_FLOOR {
        0.0
    } else {
        value
    }
}

pub struct EffectsSource<S: Source<Item = f32>> {
    source: S,
    chain: Chain,
    channels: ChannelCount,
    sample_rate: SampleRate,
    pending: Option<f32>,
    transport: Option<TransportGate>,
}

impl<S: Source<Item = f32>> EffectsSource<S> {
    pub fn new(source: S, params: Arc<EffectsParams>) -> Self {
        let channels = source.channels();
        let sample_rate = source.sample_rate();
        Self {
            source,
            chain: Chain::new(params, sample_rate.get()),
            channels,
            sample_rate,
            pending: None,
            transport: None,
        }
    }

    pub(crate) fn with_transport(
        source: S,
        params: Arc<EffectsParams>,
        transport: TransportState,
    ) -> Self {
        let channels = source.channels();
        let sample_rate = source.sample_rate();
        Self {
            source,
            chain: Chain::new(params, sample_rate.get()),
            channels,
            sample_rate,
            pending: None,
            transport: Some(TransportGate::new(transport, sample_rate.get())),
        }
    }
}

impl<S: Source<Item = f32>> Iterator for EffectsSource<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if let Some(right) = self.pending.take() {
            return Some(right);
        }
        let left = self.source.next()?;
        if self.channels.get() != 2 {
            return Some(left);
        }
        let Some(right) = self.source.next() else {
            return Some(left);
        };
        let (left, right) = match self.transport.as_mut() {
            Some(gate) => gate.apply(left, right, &mut self.chain),
            None => (left, right),
        };
        let (left, right) = self.chain.frame(left, right);
        self.pending = Some(right);
        Some(left)
    }
}

impl<S: Source<Item = f32>> Source for EffectsSource<S> {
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
        self.source.try_seek(pos)?;
        self.pending = None;
        self.chain.reset();
        Ok(())
    }
}
