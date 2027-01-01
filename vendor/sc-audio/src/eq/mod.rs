mod gain;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use rodio::Source;
use rodio::source::SeekError;
use sc_dsp::eq::EqProcessor;

use crate::types::{ChannelCount, EqParams, SampleRate};

pub use gain::GainSource;
pub use sc_dsp::eq::{
    EqFormat, EqImport, auto_preamp, band_gains, decode, export, import, resolve_preamp,
};

pub struct EqSource<S: Source<Item = f32>> {
    source: S,
    params: Arc<RwLock<EqParams>>,
    gen_counter: Arc<AtomicU64>,
    seen_gen: u64,
    processor: EqProcessor,
    channels: ChannelCount,
    sample_rate: SampleRate,
    pending: [f32; 8],
    pending_len: usize,
    pending_pos: usize,
}

impl<S: Source<Item = f32>> EqSource<S> {
    pub fn new(source: S, params: Arc<RwLock<EqParams>>, gen_counter: Arc<AtomicU64>) -> Self {
        let sample_rate = source.sample_rate();
        let channels = source.channels();
        let seen_gen = gen_counter.load(Ordering::Acquire);
        let initial = params.read().map(|guard| *guard).unwrap_or_default();
        let processor = EqProcessor::new(sample_rate.get(), usize::from(channels.get()), initial);
        Self {
            source,
            params,
            gen_counter,
            seen_gen,
            processor,
            channels,
            sample_rate,
            pending: [0.0; 8],
            pending_len: 0,
            pending_pos: 0,
        }
    }

    fn sync_params(&mut self) {
        let current = self.gen_counter.load(Ordering::Acquire);
        if current == self.seen_gen {
            return;
        }
        if let Ok(guard) = self.params.try_read() {
            self.seen_gen = current;
            self.processor.set_params(*guard);
        }
    }
}

impl<S: Source<Item = f32>> Iterator for EqSource<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.pending_pos < self.pending_len {
            let sample = self.pending[self.pending_pos];
            self.pending_pos += 1;
            return Some(sample);
        }
        self.sync_params();
        let ch = usize::from(self.channels.get()).min(self.pending.len());
        let first = self.source.next()?;
        if self.processor.is_bypassed() {
            return Some(first);
        }
        self.pending[0] = first;
        for slot in self.pending.iter_mut().take(ch).skip(1) {
            *slot = self.source.next().unwrap_or(0.0);
        }
        self.processor
            .process_interleaved(&mut self.pending[..ch], ch);
        self.pending_len = ch;
        self.pending_pos = 1;
        Some(self.pending[0])
    }
}

impl<S: Source<Item = f32>> Source for EqSource<S> {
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
        self.pending_len = 0;
        self.pending_pos = 0;
        self.processor.reset();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZero;

    use rodio::buffer::SamplesBuffer;

    use super::*;
    use crate::types::EQ_BANDS;

    const RATE: u32 = 48_000;
    const KHZ_QUARTER_PERIOD_SAMPLES: usize = 24;
    const BASS_DESTROYER: [f64; EQ_BANDS] =
        [12.0, 12.0, 10.0, 7.0, 3.0, 0.0, -2.0, -4.0, -4.0, -5.0];

    fn sine(frequency: f32, seconds: f32) -> SamplesBuffer {
        let samples = (0..(RATE as f32 * seconds) as usize)
            .flat_map(|i| {
                let value =
                    (i as f32 / RATE as f32 * frequency * std::f32::consts::TAU).sin() * 0.5;
                [value, value]
            })
            .collect::<Vec<_>>();
        SamplesBuffer::new(
            NonZero::new(2).unwrap(),
            NonZero::new(RATE).unwrap(),
            samples,
        )
    }

    fn params(gains: [f64; EQ_BANDS], preamp: f64) -> (Arc<RwLock<EqParams>>, Arc<AtomicU64>) {
        (
            Arc::new(RwLock::new(EqParams {
                enabled: true,
                gains,
                preamp,
            })),
            Arc::new(AtomicU64::new(1)),
        )
    }

    fn set(
        params: &RwLock<EqParams>,
        gen_counter: &AtomicU64,
        gains: [f64; EQ_BANDS],
        preamp: f64,
    ) {
        let mut params = params.write().unwrap();
        params.gains = gains;
        params.preamp = preamp;
        drop(params);
        gen_counter.fetch_add(1, Ordering::Release);
    }

    fn left(samples: &[f32]) -> Vec<f32> {
        samples.iter().step_by(2).copied().collect()
    }

    fn peak(samples: &[f32]) -> f32 {
        samples
            .iter()
            .fold(0.0, |peak, sample| peak.max(sample.abs()))
    }

    fn largest_step(samples: &[f32]) -> f32 {
        left(samples)
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).abs())
            .fold(0.0, f32::max)
    }

    #[test]
    fn starts_with_the_curve_already_applied() {
        let (p, g) = params([0.0; EQ_BANDS], -12.0);
        let source = EqSource::new(sine(1000.0, 0.1), p, g);
        let head = source.take(RATE as usize / 100).collect::<Vec<_>>();
        assert!((peak(&head) - 0.5 * 0.251).abs() < 0.005, "{}", peak(&head));
    }

    #[test]
    fn preamp_change_glides() {
        let (p, g) = params([0.0; EQ_BANDS], 0.0);
        let mut source = EqSource::new(sine(1000.0, 1.0), p.clone(), g.clone());
        let mut output = source
            .by_ref()
            .take(RATE as usize / 2 + KHZ_QUARTER_PERIOD_SAMPLES)
            .collect::<Vec<_>>();
        set(&p, &g, [0.0; EQ_BANDS], -12.0);
        output.extend(source);

        assert!(largest_step(&output) < 0.07, "{}", largest_step(&output));
        let tail = &output[output.len() - RATE as usize / 5..];
        assert!((peak(tail) - 0.5 * 0.251).abs() < 0.005, "{}", peak(tail));
    }

    #[test]
    fn bass_preset_switch_stays_below_full_scale() {
        let preamp = auto_preamp(&BASS_DESTROYER);
        let (p, g) = params([0.0; EQ_BANDS], 0.0);
        let mut source = EqSource::new(sine(60.0, 2.0), p.clone(), g.clone());
        let before = source.by_ref().take(RATE as usize).collect::<Vec<_>>();
        set(&p, &g, BASS_DESTROYER, preamp);
        let switched = source.by_ref().take(RATE as usize / 2).collect::<Vec<_>>();
        set(&p, &g, [0.0; EQ_BANDS], 0.0);
        let back = source.collect::<Vec<_>>();

        let ceiling = peak(&switched[switched.len() / 2..]).max(peak(&before)) * 1.05;
        assert!(peak(&switched) <= ceiling, "{}", peak(&switched));
        assert!(peak(&back) <= ceiling, "{}", peak(&back));
        assert!(
            largest_step(&switched) < 0.01,
            "{}",
            largest_step(&switched)
        );
        assert!(largest_step(&back) < 0.01, "{}", largest_step(&back));
    }

    #[test]
    fn toggling_fades_between_dry_and_eq() {
        let (p, g) = params([0.0; EQ_BANDS], -12.0);
        let mut source = EqSource::new(sine(1000.0, 1.0), p.clone(), g.clone());
        let mut output = source
            .by_ref()
            .take(RATE as usize / 4 + KHZ_QUARTER_PERIOD_SAMPLES)
            .collect::<Vec<_>>();
        p.write().unwrap().enabled = false;
        g.fetch_add(1, Ordering::Release);
        output.extend(source.by_ref().take(RATE as usize / 4));
        p.write().unwrap().enabled = true;
        g.fetch_add(1, Ordering::Release);
        output.extend(source);

        assert!(largest_step(&output) < 0.07, "{}", largest_step(&output));
        let middle = &output[RATE as usize / 2 - RATE as usize / 10..RATE as usize / 2];
        assert!((peak(middle) - 0.5).abs() < 0.005, "{}", peak(middle));
    }
}
