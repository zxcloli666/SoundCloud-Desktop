use std::f64::consts::PI;
use std::sync::{Arc, OnceLock};

pub const HALF_TAPS: usize = 32;
pub const TAPS: usize = HALF_TAPS * 2;
pub const CENTER_OFFSET: usize = HALF_TAPS - 1;

const UP_PHASES: usize = 512;
const DOWN_PHASES: usize = 256;
const KAISER_BETA: f64 = 10.5;
pub const PASSBAND_CUTOFF: f64 = 0.945;

pub struct SincTable {
    phases: usize,
    rows: Vec<[f32; TAPS]>,
}

impl SincTable {
    pub fn upsample() -> &'static Arc<Self> {
        static TABLE: OnceLock<Arc<SincTable>> = OnceLock::new();
        TABLE.get_or_init(|| Arc::new(Self::build(UP_PHASES, PASSBAND_CUTOFF)))
    }

    pub fn downsample(cutoff: f64) -> Arc<Self> {
        Arc::new(Self::build(
            DOWN_PHASES,
            cutoff.clamp(0.10, PASSBAND_CUTOFF),
        ))
    }

    pub fn downsample_cached(cache: &mut Option<(u32, Arc<Self>)>, step: f64) -> &Self {
        let cutoff = (PASSBAND_CUTOFF / step).clamp(0.10, PASSBAND_CUTOFF);
        let bucket = (cutoff * 200.0).round() as u32;
        if !matches!(cache, Some((cached, _)) if *cached == bucket) {
            *cache = Some((bucket, Self::downsample(f64::from(bucket) / 200.0)));
        }
        cache.as_ref().unwrap().1.as_ref()
    }

    fn build(phases: usize, cutoff: f64) -> Self {
        let mut rows = vec![[0.0f32; TAPS]; phases + 1];
        let inv_i0 = 1.0 / bessel_i0(KAISER_BETA);
        let half = HALF_TAPS as f64;
        for (p, row) in rows.iter_mut().enumerate() {
            let frac = p as f64 / phases as f64;
            let mut sum = 0.0f64;
            let mut tmp = [0.0f64; TAPS];
            for (i, slot) in tmp.iter_mut().enumerate() {
                let t = (i as f64 - CENTER_OFFSET as f64) - frac;
                let r = t / half;
                let win = if r.abs() >= 1.0 {
                    0.0
                } else {
                    bessel_i0(KAISER_BETA * (1.0 - r * r).sqrt()) * inv_i0
                };
                let sinc = if t.abs() < 1e-12 {
                    cutoff
                } else {
                    (PI * cutoff * t).sin() / (PI * t)
                };
                let w = sinc * win;
                *slot = w;
                sum += w;
            }
            let norm = if sum.abs() > 1e-12 { 1.0 / sum } else { 1.0 };
            for (dst, &src) in row.iter_mut().zip(tmp.iter()) {
                *dst = (src * norm) as f32;
            }
        }
        Self { phases, rows }
    }

    #[inline]
    pub fn convolve(&self, xs: &[f32], phase: f64) -> f32 {
        let pos = phase.clamp(0.0, 1.0) * self.phases as f64;
        let idx = (pos as usize).min(self.phases - 1);
        let frac = (pos - idx as f64) as f32;
        let xs: &[f32; TAPS] = xs[..TAPS].try_into().unwrap();
        let w0 = &self.rows[idx];
        let w1 = &self.rows[idx + 1];
        let mut a0 = 0.0f32;
        let mut a1 = 0.0f32;
        let mut i = 0;
        while i < TAPS {
            let x0 = xs[i];
            let x1 = xs[i + 1];
            let x2 = xs[i + 2];
            let x3 = xs[i + 3];
            a0 += x0 * w0[i] + x1 * w0[i + 1] + x2 * w0[i + 2] + x3 * w0[i + 3];
            a1 += x0 * w1[i] + x1 * w1[i + 1] + x2 * w1[i + 2] + x3 * w1[i + 3];
            i += 4;
        }
        a0 + (a1 - a0) * frac
    }

    #[inline]
    pub fn convolve_stereo(&self, xl: &[f32], xr: &[f32], phase: f64) -> (f32, f32) {
        let pos = phase.clamp(0.0, 1.0) * self.phases as f64;
        let idx = (pos as usize).min(self.phases - 1);
        let frac = (pos - idx as f64) as f32;
        let xl: &[f32; TAPS] = xl[..TAPS].try_into().unwrap();
        let xr: &[f32; TAPS] = xr[..TAPS].try_into().unwrap();
        let w0 = &self.rows[idx];
        let w1 = &self.rows[idx + 1];
        let mut l0 = 0.0f32;
        let mut l1 = 0.0f32;
        let mut r0 = 0.0f32;
        let mut r1 = 0.0f32;
        let mut i = 0;
        while i < TAPS {
            let a0 = w0[i];
            let a1 = w0[i + 1];
            let a2 = w0[i + 2];
            let a3 = w0[i + 3];
            let b0 = w1[i];
            let b1 = w1[i + 1];
            let b2 = w1[i + 2];
            let b3 = w1[i + 3];
            l0 += xl[i] * a0 + xl[i + 1] * a1 + xl[i + 2] * a2 + xl[i + 3] * a3;
            l1 += xl[i] * b0 + xl[i + 1] * b1 + xl[i + 2] * b2 + xl[i + 3] * b3;
            r0 += xr[i] * a0 + xr[i + 1] * a1 + xr[i + 2] * a2 + xr[i + 3] * a3;
            r1 += xr[i] * b0 + xr[i + 1] * b1 + xr[i + 2] * b2 + xr[i + 3] * b3;
            i += 4;
        }
        (l0 + (l1 - l0) * frac, r0 + (r1 - r0) * frac)
    }
}

fn bessel_i0(x: f64) -> f64 {
    let half = 0.5 * x;
    let mut sum = 1.0;
    let mut term = 1.0;
    for k in 1..32 {
        let ratio = half / k as f64;
        term *= ratio * ratio;
        sum += term;
        if term < sum * 1e-16 {
            break;
        }
    }
    sum
}
