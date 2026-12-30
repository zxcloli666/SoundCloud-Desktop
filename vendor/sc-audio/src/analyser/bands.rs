use std::f32::consts::PI;
use std::sync::Arc;

use rustfft::num_complex::Complex;
use rustfft::{Fft, FftPlanner};

use super::FFT_SIZE;

pub const NUM_BINS: usize = 64;
const MIN_FREQ_HZ: f32 = 50.0;
const SILENCE_PEAK: f32 = 1e-4;
const FULL_SCALE_MAGNITUDE: f32 = 32.0;
const SMOOTHING: f32 = 0.55;

pub struct Bands {
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    buffer: Vec<Complex<f32>>,
    smooth: Vec<f32>,
}

impl Bands {
    pub fn new() -> Self {
        let window = (0..FFT_SIZE)
            .map(|i| 0.5 * (1.0 - (2.0 * PI * i as f32 / (FFT_SIZE - 1) as f32).cos()))
            .collect();
        Self {
            fft: FftPlanner::<f32>::new().plan_fft_forward(FFT_SIZE),
            window,
            buffer: vec![Complex::new(0.0, 0.0); FFT_SIZE],
            smooth: vec![0.0; NUM_BINS],
        }
    }

    pub fn is_silent(samples: &[f32]) -> bool {
        samples.iter().fold(0.0f32, |peak, s| peak.max(s.abs())) < SILENCE_PEAK
    }

    pub fn frame(&mut self, samples: &[f32], sample_rate: f32) -> Vec<f32> {
        for (i, slot) in self.buffer.iter_mut().enumerate() {
            *slot = Complex::new(samples[i] * self.window[i], 0.0);
        }
        self.fft.process(&mut self.buffer);

        let nyquist = (sample_rate * 0.5).max(1.0);
        let magnitudes = FFT_SIZE / 2;
        let log_min = MIN_FREQ_HZ.ln();
        let log_range = (nyquist.ln() - log_min).max(1e-3);

        let mut bins = vec![0.0f32; NUM_BINS];
        for (i, c) in self.buffer.iter().take(magnitudes).enumerate() {
            let freq = (i as f32) * nyquist / (magnitudes as f32);
            if freq < MIN_FREQ_HZ {
                continue;
            }
            let pos = ((freq.ln() - log_min) / log_range).clamp(0.0, 0.999);
            let idx = (pos * NUM_BINS as f32) as usize;
            let mag = (c.re * c.re + c.im * c.im).sqrt();
            if mag > bins[idx] {
                bins[idx] = mag;
            }
        }

        let inv_log = 1.0 / 10.0_f32.ln();
        for (bin, smooth) in bins.iter_mut().zip(self.smooth.iter_mut()) {
            let v = (*bin / FULL_SCALE_MAGNITUDE).min(1.0);
            let compressed = (1.0 + v * 9.0).ln() * inv_log;
            *smooth = *smooth * SMOOTHING + compressed * (1.0 - SMOOTHING);
            *bin = *smooth;
        }
        bins
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 44_100.0;

    fn tone(frequency: f32, amplitude: f32) -> Vec<f32> {
        (0..FFT_SIZE)
            .map(|i| (2.0 * PI * frequency * i as f32 / RATE).sin() * amplitude)
            .collect()
    }

    fn loudest(bins: &[f32]) -> usize {
        bins.iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(index, _)| index)
            .unwrap()
    }

    fn settled(bands: &mut Bands, samples: &[f32]) -> Vec<f32> {
        (0..30).map(|_| bands.frame(samples, RATE)).last().unwrap()
    }

    #[test]
    fn a_low_tone_lands_below_a_high_tone() {
        let mut bands = Bands::new();
        let low = loudest(&settled(&mut bands, &tone(200.0, 0.8)));
        let high = loudest(&settled(&mut Bands::new(), &tone(5000.0, 0.8)));
        assert!(low < high, "{low} vs {high}");
    }

    #[test]
    fn louder_input_gives_taller_bins() {
        let mut bands = Bands::new();
        let quiet = settled(&mut bands, &tone(1000.0, 0.05));
        let loud = settled(&mut Bands::new(), &tone(1000.0, 0.8));
        assert!(loud.iter().sum::<f32>() > quiet.iter().sum::<f32>());
    }

    #[test]
    fn bins_stay_in_the_unit_range() {
        let mut bands = Bands::new();
        let frame = settled(&mut bands, &tone(1000.0, 1.0));
        assert_eq!(frame.len(), NUM_BINS);
        assert!(frame.iter().all(|bin| (0.0..=1.0).contains(bin)));
    }

    #[test]
    fn silence_is_told_from_music() {
        assert!(Bands::is_silent(&[0.0; FFT_SIZE]));
        assert!(!Bands::is_silent(&tone(440.0, 0.1)));
    }
}
