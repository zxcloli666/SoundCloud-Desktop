use std::f32::consts::TAU;
use std::num::NonZero;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rodio::Source;
use rodio::buffer::SamplesBuffer;

use super::*;

const RATE: u32 = 48_000;

type Frames = Vec<(f32, f32)>;

fn buffer(frames: &[(f32, f32)]) -> SamplesBuffer {
    let samples = frames.iter().flat_map(|&(l, r)| [l, r]).collect::<Vec<_>>();
    SamplesBuffer::new(
        NonZero::new(2).unwrap(),
        NonZero::new(RATE).unwrap(),
        samples,
    )
}

fn secs(s: f32) -> usize {
    (RATE as f32 * s) as usize
}

fn sine(hz: f32, amplitude: f32, seconds: f32) -> Frames {
    (0..secs(seconds))
        .map(|i| {
            let v = (i as f32 / RATE as f32 * hz * TAU).sin() * amplitude;
            (v, v)
        })
        .collect()
}

fn noise(amplitude: f32, seconds: f32) -> Frames {
    let mut seed = 0x1234_5678u32;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed as f32 / u32::MAX as f32 * 2.0 - 1.0) * amplitude
    };
    (0..secs(seconds)).map(|_| (next(), next())).collect()
}

fn settings(change: impl FnOnce(&mut Settings)) -> Settings {
    let mut settings = Settings::default();
    change(&mut settings);
    settings
}

fn params(settings: Settings, premium: bool) -> Arc<EffectsParams> {
    let params = Arc::new(EffectsParams::new());
    params.set(settings);
    params.set_premium(premium);
    params
}

fn pairs(samples: Vec<f32>) -> Frames {
    samples.chunks(2).map(|pair| (pair[0], pair[1])).collect()
}

fn render(input: &[(f32, f32)], params: Arc<EffectsParams>) -> Frames {
    pairs(EffectsSource::new(buffer(input), params).collect())
}

fn energy(frames: &[(f32, f32)]) -> (f64, f64) {
    frames.iter().fold((0.0, 0.0), |(l, r), &(a, b)| {
        (l + (a as f64).powi(2), r + (b as f64).powi(2))
    })
}

fn rms_db(frames: &[(f32, f32)]) -> f64 {
    10.0 * (energy(frames).0 / frames.len() as f64).log10()
}

fn peak(frames: &[(f32, f32)]) -> f32 {
    frames
        .iter()
        .fold(0.0, |top, &(l, r)| top.max(l.abs()).max(r.abs()))
}

fn same_bits(a: &[(f32, f32)], b: &[(f32, f32)]) -> bool {
    a.iter()
        .zip(b)
        .all(|(x, y)| x.0.to_bits() == y.0.to_bits() && x.1.to_bits() == y.1.to_bits())
}

fn largest_step(frames: &[(f32, f32)]) -> f32 {
    frames
        .windows(2)
        .map(|pair| (pair[1].0 - pair[0].0).abs())
        .fold(0.0, f32::max)
}

fn impulse(seconds: f32) -> Frames {
    let mut frames = vec![(0.0, 0.0); secs(seconds)];
    frames[0] = (0.8, 0.8);
    frames
}

#[test]
fn reverb_rings_after_an_impulse() {
    let input = impulse(3.0);
    let room = |size: f32| settings(|s| (s.reverb, s.room) = (0.6, size));
    let dry = render(&input, params(Settings::default(), true));
    let wet = render(&input, params(room(0.5), true));
    let small = render(&input, params(room(0.0), true));
    let large = render(&input, params(room(1.0), true));

    let tail = |frames: &[(f32, f32)]| energy(&frames[secs(0.3)..secs(1.5)]).0;
    let late = |frames: &[(f32, f32)]| energy(&frames[secs(1.5)..secs(3.0)]).0;
    eprintln!(
        "reverb tail energy 0.3-1.5s: dry {:e} wet {:e}; 1.5-3s small room {:e} large room {:e}",
        tail(&dry),
        tail(&wet),
        late(&small),
        late(&large)
    );
    assert_eq!(tail(&dry), 0.0);
    assert!(tail(&wet) > 1e-4);
    assert!(late(&large) > late(&small) * 5.0);
}

#[test]
fn reverb_level_stays_near_the_dry_level() {
    let input = noise(0.3, 4.0);
    let wet = render(&input, params(settings(|s| s.reverb = 1.0), true));
    let shift = rms_db(&wet[secs(1.0)..]) - rms_db(&input[secs(1.0)..]);
    eprintln!("full reverb level against dry: {shift:.1} dB");
    assert!(shift.abs() < 6.0, "{shift}");
}

#[test]
fn eight_d_swaps_sides_over_one_period() {
    let hz = 0.2;
    let period = secs(1.0 / hz);
    let input = sine(440.0, 0.5, 1.0 / hz);
    let output = render(
        &input,
        params(settings(|s| (s.eight_d, s.eight_d_hz) = (true, hz)), true),
    );
    assert_eq!(output.len(), period);

    let first = energy(&output[..period / 2]);
    let second = energy(&output[period / 2..]);
    eprintln!(
        "8D energy L/R: first half {:.2}/{:.2}, second half {:.2}/{:.2}",
        first.0, first.1, second.0, second.1
    );
    assert!(first.1 > first.0 * 1.5);
    assert!(second.0 > second.1 * 1.5);
}

fn bass_gain_db(hz: f32, bass_db: f32) -> f64 {
    let input = sine(hz, 0.251, 2.0);
    let output = render(&input, params(settings(|s| s.bass_db = bass_db), true));
    rms_db(&output[secs(1.0)..]) - rms_db(&input[secs(1.0)..])
}

#[test]
fn bass_boost_lifts_lows_over_mids() {
    let low = bass_gain_db(60.0, 9.0);
    let mid = bass_gain_db(1000.0, 9.0);
    eprintln!(
        "bass +9 dB: 60 Hz {low:.2} dB, 1 kHz {mid:.2} dB, spread {:.2} dB",
        low - mid
    );
    assert!(low >= 7.0, "{low}");
    assert!(mid.abs() <= 0.5, "{mid}");
}

#[test]
fn full_scale_input_stays_finite_and_unclipped() {
    let everything = settings(|s| {
        s.reverb = 1.0;
        s.room = 1.0;
        s.eight_d = true;
        s.bass_db = 12.0;
    });
    let inputs = [
        sine(60.0, 1.0, 3.0),
        sine(1000.0, 1.0, 1.0),
        noise(1.0, 2.0),
    ];
    for input in inputs {
        let output = render(&input, params(everything, true));
        assert!(output.iter().all(|f| f.0.is_finite() && f.1.is_finite()));
    }
    let bass = settings(|s| s.bass_db = 12.0);
    let output = render(&sine(60.0, 1.0, 3.0), params(bass, true));
    assert!(peak(&output) > 1.5, "{}", peak(&output));
}

#[test]
fn bypass_is_bit_exact_without_premium() {
    let everything = settings(|s| {
        s.reverb = 1.0;
        s.eight_d = true;
        s.bass_db = 12.0;
    });
    let input = noise(0.9, 1.0);
    let output = render(&input, params(everything, false));
    assert!(same_bits(&input, &output));
}

#[test]
fn losing_and_regaining_star_keeps_the_settings() {
    let everything = settings(|s| {
        s.reverb = 0.5;
        s.eight_d = true;
        s.bass_db = 6.0;
    });
    let params = params(everything, true);
    let input = noise(0.5, 3.0);
    let mut source = EffectsSource::new(buffer(&input), params.clone());
    let mut output = source.by_ref().take(secs(1.0) * 2).collect::<Vec<_>>();
    params.set_premium(false);
    output.extend(source.by_ref().take(secs(1.0) * 2));
    params.set_premium(true);
    output.extend(source);
    let frames = pairs(output);

    let settled = secs(1.0) + secs(0.8)..secs(2.0);
    assert!(same_bits(&frames[settled.clone()], &input[settled]));
    let back = secs(2.5)..frames.len();
    let differs = frames[back.clone()]
        .iter()
        .zip(&input[back])
        .any(|(a, b)| (a.0 - b.0).abs() > 1e-3);
    assert!(differs);
}

#[test]
fn toggling_does_not_click() {
    let params = params(Settings::default(), true);
    let input = sine(200.0, 0.5, 2.0);
    let mut source = EffectsSource::new(buffer(&input), params.clone());
    let mut output = source.by_ref().take(secs(0.5) * 2).collect::<Vec<_>>();
    params.set(settings(|s| s.bass_db = 12.0));
    output.extend(source.by_ref().take(secs(0.7) * 2));
    params.set(Settings::default());
    output.extend(source);

    let step = largest_step(&pairs(output));
    eprintln!("largest sample step while toggling bass: {step:.4}");
    assert!(step < 0.1, "{step}");
}

#[test]
fn seek_clears_the_tail() {
    let params = params(settings(|s| s.reverb = 1.0), true);
    let mut source = EffectsSource::new(buffer(&impulse(2.0)), params);
    let _ = source.by_ref().take(secs(0.5) * 2).count();
    source.try_seek(Duration::from_millis(1500)).unwrap();
    assert!(source.take(2000).all(|sample| sample == 0.0));
}

fn time_render(input: &[(f32, f32)], params: Arc<EffectsParams>) -> Duration {
    let source = EffectsSource::new(buffer(input), params);
    let start = Instant::now();
    let sum: f32 = source.sum();
    std::hint::black_box(sum);
    start.elapsed()
}

#[test]
fn cpu_cost_per_block() {
    let input = noise(0.5, 10.0);
    let all = settings(|s| {
        s.reverb = 0.6;
        s.eight_d = true;
        s.bass_db = 6.0;
    });
    let busy = time_render(&input, params(all, true));
    let quiet = time_render(&input, params(Settings::default(), true));
    let per_us = |took: Duration| input.len() as f64 / took.as_micros() as f64;
    let per_ns = |took: Duration| took.as_nanos() as f64 / input.len() as f64;
    eprintln!(
        "cpu ({}): all effects {:.2} frames/us ({:.0} ns/frame), bypassed {:.2} frames/us ({:.0} ns/frame)",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
        per_us(busy),
        per_ns(busy),
        per_us(quiet),
        per_ns(quiet)
    );
    assert!(per_us(busy) > 0.0);
}

#[test]
fn warmth_tames_high_frequencies_in_the_reverb_tail() {
    let input = sine(5_000.0, 0.5, 2.0);
    let bright = render(
        &input,
        params(
            settings(|s| {
                s.reverb = 0.8;
                s.room = 0.5;
                s.warmth = 0.0;
            }),
            true,
        ),
    );
    let warm = render(
        &input,
        params(
            settings(|s| {
                s.reverb = 0.8;
                s.room = 0.5;
                s.warmth = 1.0;
            }),
            true,
        ),
    );
    let dry = render(&input, params(Settings::default(), true));
    let wet_diff = |out: &[(f32, f32)]| -> f64 {
        out[secs(0.5)..]
            .iter()
            .zip(&dry[secs(0.5)..])
            .map(|(a, b)| {
                let d = f64::from(a.0 - b.0 * 0.76);
                d * d
            })
            .sum()
    };
    let bright_e = wet_diff(&bright);
    let warm_e = wet_diff(&warm);
    eprintln!("5 kHz wet energy: bright {bright_e:.2}, warm {warm_e:.2}");
    assert!(bright_e > warm_e * 3.0, "{bright_e} vs {warm_e}");
}

#[test]
fn highpass_keeps_sub_bass_clean_in_the_reverb_tail() {
    let mut low = sine(50.0, 0.5, 0.5);
    low.resize(secs(1.5), (0.0, 0.0));
    let mut mid = sine(1_000.0, 0.5, 0.5);
    mid.resize(secs(1.5), (0.0, 0.0));
    let fx = settings(|s| {
        s.reverb = 0.6;
        s.room = 0.5;
        s.warmth = 0.2;
    });
    let low_out = render(&low, params(fx, true));
    let mid_out = render(&mid, params(fx, true));
    let low_tail = energy(&low_out[secs(0.6)..secs(1.4)]).0;
    let mid_tail = energy(&mid_out[secs(0.6)..secs(1.4)]).0;
    eprintln!("reverb tail energy: 50 Hz {low_tail:.4}, 1 kHz {mid_tail:.4}");
    assert!(mid_tail > low_tail * 5.0, "{mid_tail} vs {low_tail}");
}

#[test]
fn pause_lets_reverb_tail_ring_out_without_clicking() {
    use crate::clock::OutputFormat;
    use crate::decode::create_player;
    use crate::sound::Sound;
    use rodio::mixer::mixer;

    let mut wav = Vec::new();
    let total_frames = RATE as usize * 2;
    let data_bytes = (total_frames * 2 * 2) as u32;
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 4).to_le_bytes());
    wav.extend_from_slice(&4u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for i in 0..total_frames {
        let v = ((i as f32 / RATE as f32 * 440.0 * TAU).sin() * 0.6 * i16::MAX as f32) as i16;
        wav.extend_from_slice(&v.to_le_bytes());
        wav.extend_from_slice(&v.to_le_bytes());
    }

    let bytes: crate::decode::Bytes = wav.into();
    let ch = NonZero::new(2).unwrap();
    let sr = NonZero::new(RATE).unwrap();
    let (mix, mut out) = mixer(ch, sr);
    let sound = Sound::new();
    sound.effects.set_premium(true);
    sound.effects.set(settings(|s| {
        s.reverb = 0.6;
        s.room = 0.7;
    }));
    let speed = Arc::new(std::sync::atomic::AtomicU64::new(1.0f64.to_bits()));
    let built = create_player(
        &crate::decode::ActiveSource::Bytes(bytes),
        &mix,
        OutputFormat {
            channels: 2,
            sample_rate: RATE,
        },
        speed,
        1.0,
        Arc::new(std::sync::atomic::AtomicU32::new(1.0f32.to_bits())),
        false,
        sound,
        crate::analyser::AnalyserBuffer::new(),
        crate::decode::StartAt::Zero,
        false,
        None,
        Arc::new(std::sync::atomic::AtomicBool::new(false)),
    )
    .unwrap();

    let playing: Vec<f32> = out.by_ref().take(secs(0.6) * 2).collect();
    assert!(energy(&pairs(playing)).0 > 1.0);

    built.player.pause();
    built.seek.hold();
    let after_pause = pairs(out.by_ref().take(secs(1.2) * 2).collect());
    let early_tail = energy(&after_pause[secs(0.05)..secs(0.45)]).0;
    let late_tail = energy(&after_pause[secs(0.8)..secs(1.2)]).0;
    let click = largest_step(&after_pause[..secs(0.05)]);
    eprintln!("pause tail early {early_tail:.4}, late {late_tail:.4}, step {click:.4}");
    assert!(
        early_tail > 1e-2,
        "expected audible reverb tail after pause: {early_tail}"
    );
    assert!(
        late_tail < early_tail * 0.5,
        "expected tail to decay: {late_tail} vs {early_tail}"
    );
    assert!(click < 0.15, "unexpected click on pause: {click}");

    built.player.stop();
}

#[test]
fn three_stage_convolver_matches_direct_convolution() {
    use super::convolver::Convolver;
    use super::impulse::{HEAD_BLOCK, TAIL_BLOCK, from_time_domain};

    let ir_len = 17_000;
    let mut h_l = vec![0.0f32; ir_len];
    let mut h_r = vec![0.0f32; ir_len];
    h_l[0] = 0.5;
    h_l[511] = -0.3;
    h_l[2047] = 0.25;
    h_l[2048] = -0.35;
    h_l[8191] = 0.4;
    h_l[8192] = -0.25;
    h_l[16_500] = 0.2;
    h_r[17] = 0.6;
    h_r[2048] = 0.3;
    h_r[8192] = 0.35;
    h_r[15_999] = -0.15;

    let ir = Arc::new(from_time_domain(0, &h_l, &h_r, TAIL_BLOCK + 1));
    let mut conv = Convolver::new(ir);
    let total = 18_000;
    let mut out_l = Vec::with_capacity(total);
    let mut out_r = Vec::with_capacity(total);
    for i in 0..total {
        let (x_l, x_r) = if i == 0 {
            (1.0, 0.5)
        } else if i == 123 {
            (-0.4, 0.8)
        } else {
            (0.0, 0.0)
        };
        let (yl, yr) = conv.process(x_l, x_r);
        out_l.push(yl);
        out_r.push(yr);
    }

    let mut max_err = 0.0f32;
    for t in HEAD_BLOCK..total {
        let n = t - HEAD_BLOCK;
        let exp_l = h_l.get(n).copied().unwrap_or(0.0) * 1.0
            + if n >= 123 {
                h_l.get(n - 123).copied().unwrap_or(0.0) * -0.4
            } else {
                0.0
            };
        let exp_r = h_r.get(n).copied().unwrap_or(0.0) * 0.5
            + if n >= 123 {
                h_r.get(n - 123).copied().unwrap_or(0.0) * 0.8
            } else {
                0.0
            };
        max_err = max_err
            .max((out_l[t] - exp_l).abs())
            .max((out_r[t] - exp_r).abs());
    }
    eprintln!("three-stage vs direct max error: {max_err:e}");
    assert!(max_err < 1e-5, "{max_err}");
}
