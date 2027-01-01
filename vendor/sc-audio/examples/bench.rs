use std::time::Instant;

use sc_audio_diag::{ToneKind, generate_stereo_tone};
use sc_dsp::fx::Settings as FxSettings;
use sc_dsp::{DspControl, DspPipeline, EqParams};

const RATE: u32 = 48_000;
const CHANNELS: usize = 2;
const BLOCK_FRAMES: usize = 1024;
const AUDIO_SECS: usize = 60;

fn bench(name: &str, control: DspControl) {
    let mut pipe = DspPipeline::new(RATE, CHANNELS, control.clone());
    let tone = generate_stereo_tone(
        ToneKind::Sine {
            hz: 440.0,
            amplitude: 0.4,
        },
        RATE,
        BLOCK_FRAMES,
    );
    let blocks = (RATE as usize * AUDIO_SECS) / BLOCK_FRAMES;
    let mut buf = tone.clone();
    let started = Instant::now();
    for _ in 0..blocks {
        buf.copy_from_slice(&tone);
        pipe.process_interleaved(&mut buf);
    }
    let elapsed = started.elapsed();
    let rtf = elapsed.as_secs_f64() / AUDIO_SECS as f64;
    let snap = control.stats().snapshot();
    println!(
        "{name:24} | audio={AUDIO_SECS}s | wall={:7.2} ms | RTF={rtf:.5} ({:5.2}% CPU) | bypassed={:<5} | cb_max={} us | stages={:?}",
        elapsed.as_secs_f64() * 1000.0,
        rtf * 100.0,
        snap.bypassed,
        snap.cb_us_max,
        snap.active_stages,
    );
}

fn main() {
    let bypass = DspControl::new();
    bench("bypass (default)", bypass);

    let eq_only = DspControl::new();
    eq_only.set_eq(EqParams {
        enabled: true,
        gains: [6.0, 5.0, 4.0, 2.0, 0.0, 0.0, -1.0, 2.0, 3.0, 4.0],
        preamp: -4.0,
    });
    bench("eq 10-band + limiter", eq_only);

    let eq_fx = DspControl::new();
    eq_fx.set_premium(true);
    eq_fx.set_eq(EqParams {
        enabled: true,
        gains: [6.0, 5.0, 4.0, 2.0, 0.0, 0.0, -1.0, 2.0, 3.0, 4.0],
        preamp: -4.0,
    });
    eq_fx.set_fx(FxSettings {
        reverb: 0.45,
        room: 0.75,
        warmth: 0.65,
        eight_d: true,
        eight_d_hz: 0.15,
        bass_db: 6.0,
    });
    bench("eq + reverb + 8d + bass", eq_fx);
}
