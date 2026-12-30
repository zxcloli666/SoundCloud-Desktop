use std::sync::Arc;

use rustfft::FftPlanner;
use rustfft::num_complex::Complex;

pub const HEAD_BLOCK: usize = 512;
pub const MID_BLOCK: usize = 2048;
pub const TAIL_BLOCK: usize = 8192;

const MIN_DECAY_SECS: f32 = 0.4;
const DECAY_SPAN_SECS: f32 = 2.8;
const PRE_DELAY_SECS: f32 = 0.012;
const ATTACK_SECS: f32 = 0.008;
const TAIL_CUTOFF_FRAC: f32 = 0.80;
const TAIL_MAX_HZ: f32 = 14_000.0;
const ROOM_BUCKETS: f32 = 20.0;
const SEED_BASE: u32 = 9137;
const SEED_STEP: u32 = 7919;

pub struct StageIr {
    pub block: usize,
    pub active_bins: usize,
    pub partitions: usize,
    pub left: Vec<Complex<f32>>,
    pub right: Vec<Complex<f32>>,
}

pub struct RoomIr {
    pub bucket: u32,
    pub head: StageIr,
    pub mid: Option<StageIr>,
    pub tail: Option<StageIr>,
}

pub fn room_bucket(room: f32) -> u32 {
    (room.clamp(0.0, 1.0) * ROOM_BUCKETS).round() as u32
}

pub fn decay_secs(bucket: u32) -> f32 {
    let frac = (bucket as f32 / ROOM_BUCKETS).clamp(0.0, 1.0);
    MIN_DECAY_SECS + DECAY_SPAN_SECS * frac
}

pub fn build_room_ir(sample_rate: f32, bucket: u32) -> Arc<RoomIr> {
    let rate = sample_rate.clamp(8_000.0, 192_000.0);
    let total_pre = (rate * PRE_DELAY_SECS).round() as usize;
    let ir_pre = total_pre.saturating_sub(HEAD_BLOCK);
    let full_body = ((rate * decay_secs(bucket)).ceil() as usize)
        .saturating_sub(total_pre)
        .max(HEAD_BLOCK);
    let trimmed_body = ((full_body as f32 * TAIL_CUTOFF_FRAC).ceil() as usize).max(HEAD_BLOCK);
    let length = ir_pre + trimmed_body;
    let attack_samples = (rate * ATTACK_SECS).max(1.0);

    let left_time = generate_channel(0, length, ir_pre, full_body as f32, attack_samples);
    let right_time = generate_channel(1, length, ir_pre, full_body as f32, attack_samples);

    let tail_bins =
        (((TAIL_MAX_HZ / (rate * 0.5)).clamp(0.25, 1.0)) * TAIL_BLOCK as f32).ceil() as usize + 1;
    Arc::new(from_time_domain(
        bucket,
        &left_time,
        &right_time,
        tail_bins.min(TAIL_BLOCK + 1),
    ))
}

pub fn from_time_domain(
    bucket: u32,
    left_time: &[f32],
    right_time: &[f32],
    tail_active_bins: usize,
) -> RoomIr {
    let length = left_time.len().min(right_time.len());
    let head_end = length.min(MID_BLOCK);
    let head = build_stage(
        &left_time[..head_end],
        &right_time[..head_end],
        HEAD_BLOCK,
        HEAD_BLOCK + 1,
    );
    let mid_end = length.min(TAIL_BLOCK);
    let mid = (length > MID_BLOCK).then(|| {
        build_stage(
            &left_time[MID_BLOCK..mid_end],
            &right_time[MID_BLOCK..mid_end],
            MID_BLOCK,
            MID_BLOCK + 1,
        )
    });
    let tail = (length > TAIL_BLOCK).then(|| {
        build_stage(
            &left_time[TAIL_BLOCK..length],
            &right_time[TAIL_BLOCK..length],
            TAIL_BLOCK,
            tail_active_bins.clamp(1, TAIL_BLOCK + 1),
        )
    });
    RoomIr {
        bucket,
        head,
        mid,
        tail,
    }
}

fn build_stage(left_time: &[f32], right_time: &[f32], block: usize, active_bins: usize) -> StageIr {
    let fft_size = block * 2;
    let partitions = left_time.len().div_ceil(block).max(1);
    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(fft_size);
    let mut buf = vec![Complex::new(0.0f32, 0.0f32); fft_size];
    let mut scratch = vec![Complex::new(0.0f32, 0.0f32); fft.get_inplace_scratch_len()];

    let left = partition_fft(
        left_time,
        block,
        active_bins,
        partitions,
        fft.as_ref(),
        &mut buf,
        &mut scratch,
    );
    let right = partition_fft(
        right_time,
        block,
        active_bins,
        partitions,
        fft.as_ref(),
        &mut buf,
        &mut scratch,
    );

    StageIr {
        block,
        active_bins,
        partitions,
        left,
        right,
    }
}

fn generate_channel(
    channel: u32,
    length: usize,
    pre_delay: usize,
    full_body: f32,
    attack_samples: f32,
) -> Vec<f32> {
    let mut samples = vec![0.0f32; length];
    let body = full_body.max(1.0);
    let mut seed = SEED_BASE.wrapping_add(channel.wrapping_mul(SEED_STEP));
    let mut smooth = 0.0f32;
    let mut energy = 0.0f64;

    for (idx, slot) in samples.iter_mut().enumerate().skip(pre_delay) {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = (seed as f64 / 2_147_483_648.0 - 1.0) as f32;
        let offset = (idx - pre_delay) as f32;
        let t = (offset / body).min(1.0);
        smooth += (noise - smooth) * (0.68 - t * 0.5);
        let attack = (offset / attack_samples).min(1.0);
        let value = smooth * (-6.9 * t).exp() * attack * (1.0 - t);
        *slot = value;
        energy += f64::from(value) * f64::from(value);
    }

    let norm = if energy > 1e-12 {
        (1.0 / energy.sqrt()) as f32
    } else {
        1.0
    };
    for sample in &mut samples {
        *sample *= norm;
    }
    samples
}

fn partition_fft(
    time: &[f32],
    block: usize,
    active_bins: usize,
    partitions: usize,
    fft: &dyn rustfft::Fft<f32>,
    buf: &mut [Complex<f32>],
    scratch: &mut [Complex<f32>],
) -> Vec<Complex<f32>> {
    let scale = 1.0 / (block * 2) as f32;
    let mut spectra = Vec::with_capacity(partitions * active_bins);
    for part in 0..partitions {
        let start = part * block;
        let end = (start + block).min(time.len());
        buf.fill(Complex::new(0.0, 0.0));
        if start < end {
            for (dst, &sample) in buf.iter_mut().zip(&time[start..end]) {
                dst.re = sample;
            }
        }
        fft.process_with_scratch(buf, scratch);
        for bin in &buf[..active_bins] {
            spectra.push(Complex::new(bin.re * scale, bin.im * scale));
        }
    }
    spectra
}
