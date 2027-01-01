use std::f64::consts::TAU;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use rodio::Source;
use rodio::source::SeekError;

use super::resample::{ResampleSource, SourceTracker};
use crate::clock::{AudioClock, OutputFormat};
use crate::types::{ChannelCount, SampleRate};

struct SliceSource {
    data: Vec<f32>,
    pos: usize,
    channels: ChannelCount,
    sample_rate: SampleRate,
}

impl SliceSource {
    fn new(data: Vec<f32>, channels: u16, sample_rate: u32) -> Self {
        Self {
            data,
            pos: 0,
            channels: ChannelCount::new(channels).unwrap(),
            sample_rate: SampleRate::new(sample_rate).unwrap(),
        }
    }
}

impl Iterator for SliceSource {
    type Item = f32;

    #[inline]
    fn next(&mut self) -> Option<f32> {
        let v = *self.data.get(self.pos)?;
        self.pos += 1;
        Some(v)
    }
}

impl Source for SliceSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.channels
    }

    fn sample_rate(&self) -> SampleRate {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        let frames = self.data.len() / usize::from(self.channels.get());
        Some(Duration::from_secs_f64(
            frames as f64 / f64::from(self.sample_rate.get()),
        ))
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        let frame = (pos.as_secs_f64() * f64::from(self.sample_rate.get())).round() as usize;
        self.pos = (frame * usize::from(self.channels.get())).min(self.data.len());
        Ok(())
    }
}

fn analyze_sine(freq: f64, src_sr: u32, dst_sr: u32, rate: f64) -> (f64, f64, f64, f64) {
    let total_in = (src_sr as usize) / 2;
    let mut input = Vec::with_capacity(total_in * 2);
    for i in 0..total_in {
        let s = (TAU * freq * i as f64 / f64::from(src_sr)).sin() as f32;
        input.push(s);
        input.push(s);
    }
    let speed = Arc::new(AtomicU64::new(rate.to_bits()));
    let fmt = OutputFormat {
        channels: 2,
        sample_rate: dst_sr,
    };
    let mut rs = ResampleSource::new(SliceSource::new(input, 2, src_sr), fmt, speed, None);
    let skip = (dst_sr as usize) / 10;
    for _ in 0..skip * 2 {
        let _ = rs.next();
    }
    let n = (dst_sr as usize) / 10;
    let mut left = Vec::with_capacity(n);
    for _ in 0..n {
        left.push(f64::from(rs.next().unwrap_or(0.0)));
        let _ = rs.next();
    }
    let half = n / 2;
    let fund_bin = ((freq * rate) * (n as f64) / f64::from(dst_sr)).round() as usize;
    let mut fund_pow = 0.0f64;
    let mut noise_pow = 0.0f64;
    let mut max_spur_pow = 0.0f64;
    let mut max_spur_bin = 0usize;
    for k in 1..half {
        let step = TAU * k as f64 / n as f64;
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, &x) in left.iter().enumerate() {
            let ang = step * i as f64;
            let (s, c) = ang.sin_cos();
            re += x * c;
            im -= x * s;
        }
        let mag2 = (re * re + im * im) / ((n as f64 * 0.5).powi(2));
        if k == fund_bin {
            fund_pow = mag2;
        } else {
            noise_pow += mag2;
            if mag2 > max_spur_pow {
                max_spur_pow = mag2;
                max_spur_bin = k;
            }
        }
    }
    let fund_dbfs = 10.0 * fund_pow.max(1e-30).log10();
    let max_spur_dbfs = 10.0 * max_spur_pow.max(1e-30).log10();
    let max_spur_hz = max_spur_bin as f64 * f64::from(dst_sr) / n as f64;
    let thdn_db = 10.0 * (noise_pow.max(1e-30) / fund_pow.max(1e-30)).log10();
    (fund_dbfs, max_spur_dbfs, max_spur_hz, thdn_db)
}

fn measure_impulse(src_sr: u32, dst_sr: u32, rate: f64) -> (f64, f64) {
    let in_frames = src_sr as usize / 2;
    let imp_idx = src_sr as usize / 10;
    let target_sec = imp_idx as f64 / f64::from(src_sr);
    let mut input = vec![0.0f32; in_frames * 2];
    input[imp_idx * 2] = 1.0;
    input[imp_idx * 2 + 1] = 1.0;
    let clock = Arc::new(AudioClock::new());
    clock.reset(1, 0.0, false);
    let tracker = SourceTracker {
        id: 1,
        clock: clock.clone(),
        start_secs: 0.0,
    };
    let speed = Arc::new(AtomicU64::new(rate.to_bits()));
    let fmt = OutputFormat {
        channels: 2,
        sample_rate: dst_sr,
    };
    let mut rs = ResampleSource::new(
        SliceSource::new(input, 2, src_sr),
        fmt,
        speed,
        Some(tracker),
    );
    let out_frames = (f64::from(dst_sr) * 0.25) as usize;
    let mut best_amp = -1.0f32;
    let mut best_frame = 0usize;
    let mut best_clock_pos = 0.0f64;
    for f in 0..out_frames {
        let l = rs.next().unwrap_or(0.0);
        let _r = rs.next().unwrap_or(0.0);
        let pos = f64::from_bits(clock.source_pos_bits.load(Ordering::Relaxed));
        if l.abs() > best_amp {
            best_amp = l.abs();
            best_frame = f;
            best_clock_pos = pos;
        }
    }
    let expected_out_sec = target_sec / rate;
    let peak_out_sec = best_frame as f64 / f64::from(dst_sr);
    let peak_err_ms = (peak_out_sec - expected_out_sec) * 1000.0;
    let pos_err_ms = (best_clock_pos - target_sec) * 1000.0;
    (peak_err_ms, pos_err_ms)
}

#[test]
fn band_limited_quality_and_impulse_alignment() {
    let (f1, s1, _, t1) = analyze_sine(1000.0, 44_100, 48_000, 1.0);
    let (f18, s18, _, _) = analyze_sine(18_000.0, 44_100, 48_000, 1.0);
    let (pk_err, pos_err) = measure_impulse(44_100, 48_000, 1.0);
    let (pk_125, pos_125) = measure_impulse(44_100, 48_000, 1.25);
    assert!(f1.abs() < 0.02, "1kHz gain={f1}");
    assert!(s1 < -95.0, "1kHz spur={s1}");
    assert!(t1 < -95.0, "1kHz THD+N={t1}");
    assert!(f18.abs() < 0.05, "18kHz gain={f18}");
    assert!(s18 < -95.0, "18kHz spur={s18}");
    assert!(pk_err.abs() < 0.05, "1.0x peak_err={pk_err}");
    assert!(pos_err.abs() < 0.05, "1.0x pos_err={pos_err}");
    assert!(pk_125.abs() < 0.05, "1.25x peak_err={pk_125}");
    assert!(pos_125.abs() < 0.05, "1.25x pos_err={pos_125}");
}

#[test]
fn passthrough_is_bit_exact_and_live_speed_transitions_stay_aligned() {
    let mut input = Vec::with_capacity(4096 * 2);
    for i in 0..4096 {
        let l = ((i as f32 * 0.0713).sin() * 0.8 + (i as f32 * 0.37).cos() * 0.15).clamp(-1.0, 1.0);
        let r = ((i as f32 * 0.119).cos() * 0.7).clamp(-1.0, 1.0);
        input.push(l);
        input.push(r);
    }
    let speed = Arc::new(AtomicU64::new(1.0f64.to_bits()));
    let fmt = OutputFormat {
        channels: 2,
        sample_rate: 48_000,
    };
    let mut rs = ResampleSource::new(
        SliceSource::new(input.clone(), 2, 48_000),
        fmt,
        speed.clone(),
        None,
    );
    for (idx, &want) in input.iter().enumerate() {
        let got = rs.next().expect("passthrough ended early");
        assert_eq!(got.to_bits(), want.to_bits(), "mismatch at sample {idx}");
    }
    assert!(rs.next().is_none());

    let clock = Arc::new(AudioClock::new());
    clock.reset(1, 0.0, false);
    let tracker = SourceTracker {
        id: 1,
        clock: clock.clone(),
        start_secs: 0.0,
    };
    let long = vec![0.25f32; 48_000 * 2 * 2];
    let mut rs = ResampleSource::new(
        SliceSource::new(long, 2, 48_000),
        fmt,
        speed.clone(),
        Some(tracker),
    );
    for _ in 0..4800 * 2 {
        assert!(rs.next().is_some());
    }
    speed.store(1.25f64.to_bits(), Ordering::Relaxed);
    for _ in 0..4800 * 2 {
        assert!(rs.next().is_some());
    }
    speed.store(1.0f64.to_bits(), Ordering::Relaxed);
    for _ in 0..4800 * 2 {
        assert!(rs.next().is_some());
    }
    let pos = f64::from_bits(clock.source_pos_bits.load(Ordering::Relaxed));
    assert!((pos - 0.325).abs() < 0.002, "pos={pos}");
    rs.try_seek(Duration::from_secs_f64(0.5)).unwrap();
    let _ = rs.next().unwrap();
    let _ = rs.next().unwrap();
    let pos_after = f64::from_bits(clock.source_pos_bits.load(Ordering::Relaxed));
    assert!((pos_after - 0.5).abs() < 0.001, "pos_after={pos_after}");
}
