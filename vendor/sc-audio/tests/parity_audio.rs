use std::f32::consts::TAU;
use std::time::{Duration, Instant};

use sc_audio::master::Reference;
use sc_audio::{
    Crossfade, Curve, Engine, EngineConfig, Event, Input, LoadOptions, PreviewRequest, StepConfig,
};
use tokio::time::timeout;

const RATE: u32 = 44_100;
const STEP: StepConfig = StepConfig {
    channels: 2,
    sample_rate: RATE,
    buffer_frames: 512,
    latency_frames: 0,
    jitter_ms: 0,
};

fn wav(seconds: f32, frequency: f32, amplitude: f32) -> Vec<u8> {
    let frames = (RATE as f32 * seconds) as usize;
    let data_len = (frames * 4) as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend(b"RIFF");
    bytes.extend((36 + data_len).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(RATE.to_le_bytes());
    bytes.extend((RATE * 4).to_le_bytes());
    bytes.extend(4u16.to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(data_len.to_le_bytes());
    for frame in 0..frames {
        let value = (frame as f32 / RATE as f32 * frequency * TAU).sin() * amplitude;
        let sample = (value * i16::MAX as f32) as i16;
        bytes.extend(sample.to_le_bytes());
        bytes.extend(sample.to_le_bytes());
    }
    bytes
}

fn join_wav(first: &[u8], second: &[u8]) -> Vec<u8> {
    let mut data = first[44..].to_vec();
    data.extend(&second[44..]);
    let mut bytes = first[..44].to_vec();
    bytes[4..8].copy_from_slice(&(36 + data.len() as u32).to_le_bytes());
    bytes[40..44].copy_from_slice(&(data.len() as u32).to_le_bytes());
    bytes.extend(data);
    bytes
}

fn drain(reference: &mut Reference) {
    let mut scratch = [0.0f32; 4096];
    while reference.read(&mut scratch) > 0 {}
}

async fn collect_samples(reference: &mut Reference, needed: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(needed);
    let mut buf = [0.0f32; 2048];
    let deadline = Instant::now() + Duration::from_secs(10);
    while out.len() < needed {
        let n = reference.read(&mut buf);
        if n > 0 {
            let take = n.min(needed - out.len());
            out.extend_from_slice(&buf[..take]);
        } else {
            assert!(
                Instant::now() < deadline,
                "timed out collecting {needed} samples (got {})",
                out.len()
            );
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }
    out
}

fn rms(samples: &[f32]) -> f32 {
    let sum: f32 = samples.iter().map(|s| s * s).sum();
    (sum / samples.len().max(1) as f32).sqrt()
}

#[tokio::test]
async fn normalization_toggle_changes_rendered_output_level() {
    let engine = Engine::start_stepping(EngineConfig::default(), STEP, None);
    let mut reference = engine.master().attach_reference().unwrap();
    engine.set_volume(0.8);
    let quiet_track = wav(6.0, 440.0, 0.04);

    engine.set_normalization(true);
    engine
        .load(
            Input::Bytes(quiet_track.clone().into()),
            LoadOptions::default(),
        )
        .await
        .unwrap();
    drain(&mut reference);
    let _ = collect_samples(&mut reference, 8_000).await;
    let normalized = rms(&collect_samples(&mut reference, 16_000).await);

    engine.set_normalization(false);
    engine
        .load(Input::Bytes(quiet_track.into()), LoadOptions::default())
        .await
        .unwrap();
    drain(&mut reference);
    let _ = collect_samples(&mut reference, 8_000).await;
    let unnormalized = rms(&collect_samples(&mut reference, 16_000).await);

    assert!(
        normalized > unnormalized * 2.0,
        "expected normalized RMS ({normalized}) to be >2x unnormalized ({unnormalized})"
    );
}

#[tokio::test]
async fn preview_set_volume_scales_rendered_output_level() {
    let engine = Engine::start_stepping(EngineConfig::default(), STEP, None);
    let mut reference = engine.master().attach_reference().unwrap();
    let preview = engine.preview();

    preview
        .play(
            Input::Bytes(wav(8.0, 440.0, 0.4).into()),
            PreviewRequest {
                volume: 0.8,
                generation: 1,
                start_ms: 0,
                fade_in_ms: 0,
                crossfade_ms: 0,
                end_ms: None,
                report: false,
            },
        )
        .await
        .unwrap();

    drain(&mut reference);
    let _ = collect_samples(&mut reference, 8_000).await;
    let loud = rms(&collect_samples(&mut reference, 16_000).await);

    preview.set_volume(0.1);
    let _ = collect_samples(&mut reference, 12_000).await;
    let quiet = rms(&collect_samples(&mut reference, 16_000).await);

    assert!(loud > 0.1, "expected loud preview RMS, got {loud}");
    assert!(
        quiet < loud * 0.25 && quiet > 0.005,
        "expected quiet preview RMS ({quiet}) << loud ({loud})"
    );
    preview.stop(0, 1);
}

async fn capture_fade_ramp(
    engine: &Engine,
    reference: &mut Reference,
    target_samples: usize,
) -> Vec<f32> {
    let mut out = Vec::with_capacity(target_samples);
    let mut started = false;
    let mut buf = [0.0f32; 2048];
    let deadline = Instant::now() + Duration::from_secs(10);
    while out.len() < target_samples {
        let n = reference.read(&mut buf);
        if n > 0 {
            for &sample in &buf[..n] {
                if !started && sample.abs() > 1e-5 {
                    started = true;
                }
                if started {
                    out.push(sample);
                    if out.len() == target_samples {
                        break;
                    }
                }
            }
        } else if !engine.is_crossfading() && started {
            break;
        } else {
            assert!(Instant::now() < deadline, "timed out capturing fade ramp");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }
    out
}

#[tokio::test]
async fn crossfade_curve_changes_rendered_ramp_energy() {
    const CROSSFADE_MS: u64 = 600;
    const RAMP_SAMPLES: usize = (RATE as usize * 2 * CROSSFADE_MS as usize) / 1000;
    let silent = wav(3.0, 0.0, 0.0);
    let tone = wav(3.0, 440.0, 0.5);

    let measure = |curve: Curve| {
        let silent = silent.clone();
        let tone = tone.clone();
        async move {
            let engine = Engine::start_stepping(EngineConfig::default(), STEP, None);
            let mut reference = engine.master().attach_reference().unwrap();
            engine.set_normalization(false);
            engine.set_volume(0.6);

            engine
                .load(Input::Bytes(silent.into()), LoadOptions::default())
                .await
                .unwrap();
            let _ = collect_samples(&mut reference, 4_000).await;
            drain(&mut reference);

            engine
                .load(
                    Input::Bytes(tone.into()),
                    LoadOptions {
                        crossfade: Some(Crossfade {
                            ms: CROSSFADE_MS,
                            curve,
                        }),
                        ..LoadOptions::default()
                    },
                )
                .await
                .unwrap();

            let ramp = capture_fade_ramp(&engine, &mut reference, RAMP_SAMPLES).await;
            let q = ramp.len() / 4;
            assert!(q > 2_000, "captured fade ramp too short: {}", ramp.len());
            rms(&ramp[..q]) / rms(&ramp[3 * q..])
        }
    };

    let equal_power = measure(Curve::EqualPower).await;
    let linear = measure(Curve::Linear).await;
    let smooth = measure(Curve::Smooth).await;

    assert!(
        equal_power > linear * 1.15,
        "expected equal_power ratio ({equal_power}) > linear ({linear})"
    );
    assert!(
        linear > smooth * 1.25,
        "expected linear ratio ({linear}) > smooth ({smooth})"
    );
}

#[tokio::test]
async fn trailing_silence_emits_ended_with_silence_skipped_true() {
    let engine = Engine::start_stepping(EngineConfig::default(), STEP, None);
    engine.set_volume(0.0);
    engine.set_skip_silence(true);
    let mut events = engine.subscribe();

    let clip = join_wav(&wav(1.2, 440.0, 0.4), &wav(5.0, 0.0, 0.0));
    engine
        .load(Input::Bytes(clip.into()), LoadOptions::default())
        .await
        .unwrap();
    engine.seek(1.3).unwrap();

    let ended = timeout(Duration::from_secs(5), async {
        loop {
            let event = events.recv().await.unwrap();
            if matches!(event, Event::Ended { .. }) {
                return event;
            }
        }
    })
    .await
    .expect("ended event did not arrive");

    assert_eq!(
        ended,
        Event::Ended {
            silence_skipped: true
        }
    );
    assert!(
        engine.position() < 2.5,
        "track played into the trailing silence (position {})",
        engine.position()
    );
}

#[path = "parity_audio/moments.rs"]
mod moments;
