use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::decode::Bytes;
use crate::{Engine, EngineConfig, Event, Input, LoadOptions, OutputTick, StepConfig};

fn wav_with_rate(seconds: f64, sample_rate: u32, stereo: bool) -> Bytes {
    let channels: u16 = if stereo { 2 } else { 1 };
    let frames = (seconds * f64::from(sample_rate)).round() as usize;
    let bps: u16 = if stereo { 16 } else { 8 };
    let block_align = channels * (bps / 8);
    let data_len = (frames * usize::from(block_align)) as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&channels.to_le_bytes());
    bytes.extend_from_slice(&sample_rate.to_le_bytes());
    bytes.extend_from_slice(&(sample_rate * u32::from(block_align)).to_le_bytes());
    bytes.extend_from_slice(&block_align.to_le_bytes());
    bytes.extend_from_slice(&bps.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for i in 0..frames {
        let t = i as f64 / f64::from(sample_rate);
        let s = (t * std::f64::consts::TAU * 220.0).sin() * 0.25;
        if stereo {
            let v = (s * 32767.0) as i16;
            bytes.extend_from_slice(&v.to_le_bytes());
            bytes.extend_from_slice(&v.to_le_bytes());
        } else {
            let v = (128.0 + s * 100.0).clamp(8.0, 248.0) as u8;
            bytes.push(v);
        }
    }
    bytes.into()
}

fn audible_at(ticks: &[OutputTick], t: Instant) -> Option<f64> {
    if ticks.is_empty() {
        return None;
    }
    let seg_start = |tk: &OutputTick| tk.at + Duration::from_secs_f64(tk.latency_secs.max(0.0));
    let seg_end = |tk: &OutputTick| {
        seg_start(tk) + Duration::from_secs_f64(tk.frames as f64 / f64::from(tk.sample_rate))
    };
    let idx = ticks.partition_point(|tk| seg_start(tk) <= t);
    if idx == 0 {
        return Some(ticks[0].source_before);
    }
    let cur = &ticks[idx - 1];
    let s0 = seg_start(cur);
    let s1 = seg_end(cur);
    if t <= s1 {
        let span = (s1 - s0).as_secs_f64();
        let frac = if span > 0.0 {
            (t - s0).as_secs_f64() / span
        } else {
            0.0
        };
        return Some(cur.source_before + (cur.source_after - cur.source_before) * frac);
    }
    Some(cur.source_after)
}

#[tokio::test]
async fn stepping_2048_and_4096_buffers_stay_monotonic_and_within_one_buffer() {
    for (buffer_frames, latency_frames, jitter_ms) in [(2048, 20_480, 3), (4096, 20_480, 4)] {
        let ticks = Arc::new(Mutex::new(Vec::<OutputTick>::new()));
        let rec = ticks.clone();
        let engine = Engine::start_stepping(
            EngineConfig::default(),
            StepConfig {
                channels: 2,
                sample_rate: 48_000,
                buffer_frames,
                latency_frames,
                jitter_ms,
            },
            Some(Arc::new(move |tick| {
                if tick.source_after > tick.source_before {
                    rec.lock().unwrap().push(tick);
                }
            })),
        );
        engine.set_volume(0.0);
        let bytes = wav_with_rate(10.0, 44_100, true);
        engine
            .load(Input::Bytes(bytes), LoadOptions::default())
            .await
            .unwrap();

        tokio::time::sleep(Duration::from_millis(550)).await;
        let mut samples = Vec::new();
        let started = Instant::now();
        let until = started + Duration::from_millis(1200);
        while Instant::now() < until {
            let t0 = Instant::now();
            let pos = engine.position();
            let t1 = Instant::now();
            samples.push((t0, t1, pos));
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let last_sample_at = samples.last().map_or(until, |s| s.1);
        for _ in 0..100 {
            let covered = ticks.lock().unwrap().last().is_some_and(|tk| {
                tk.at
                    + Duration::from_secs_f64(
                        tk.latency_secs + tk.frames as f64 / f64::from(tk.sample_rate),
                    )
                    >= last_sample_at
            });
            if covered {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }

        let buf_secs = f64::from(buffer_frames) / 48_000.0;
        let mut backward = 0usize;
        let mut max_err = 0.0f64;
        let mut worst = (0usize, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
        let log = ticks.lock().unwrap().clone();
        for pair in samples.windows(2) {
            if pair[1].2 + 1e-9 < pair[0].2 {
                backward += 1;
            }
        }
        for (idx, &(t0, t1, pos)) in samples.iter().enumerate() {
            if let (Some(aud0), Some(aud1)) = (audible_at(&log, t0), audible_at(&log, t1)) {
                let lo = aud0.min(aud1);
                let hi = aud0.max(aud1);
                let err = if pos < lo {
                    lo - pos
                } else if pos > hi {
                    pos - hi
                } else {
                    0.0
                };
                if err > max_err {
                    max_err = err;
                    worst = (
                        idx,
                        pos,
                        aud0,
                        aud1,
                        (t1 - t0).as_secs_f64(),
                        (t0 - started).as_secs_f64(),
                    );
                }
            }
        }
        assert_eq!(backward, 0, "buf={buffer_frames} moved backward");
        assert!(
            max_err < buf_secs,
            "buf={buffer_frames} max_err={max_err:.4}s >= buf={buf_secs:.4}s idx={} pos={:.4} aud=[{:.4},{:.4}] span={:.4}s at={:.4}s ticks={}",
            worst.0,
            worst.1,
            worst.2,
            worst.3,
            worst.4,
            worst.5,
            log.len()
        );
        engine.stop();
    }
}

#[tokio::test]
async fn resampler_holds_exact_rate_for_8khz_and_fractional_speeds() {
    for (label, sr, stereo, rate) in [
        ("8khz_1.0", 8_000u32, false, 1.0f64),
        ("44k_0.85", 44_100u32, true, 0.85f64),
        ("44k_1.04", 44_100u32, true, 1.04f64),
        ("44k_1.25", 44_100u32, true, 1.25f64),
    ] {
        let ticks = Arc::new(Mutex::new(Vec::<OutputTick>::new()));
        let rec = ticks.clone();
        let engine = Engine::start_stepping(
            EngineConfig::default(),
            StepConfig {
                channels: 2,
                sample_rate: 48_000,
                buffer_frames: 2048,
                latency_frames: 2048,
                jitter_ms: 0,
            },
            Some(Arc::new(move |tick| {
                if tick.source_after > tick.source_before {
                    rec.lock().unwrap().push(tick);
                }
            })),
        );
        engine.set_volume(0.0);
        engine.set_rate(rate);
        let bytes = wav_with_rate(10.0, sr, stereo);
        engine
            .load(Input::Bytes(bytes), LoadOptions::default())
            .await
            .unwrap();

        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline && ticks.lock().unwrap().len() < 18 {
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        let log = ticks.lock().unwrap().clone();
        assert!(log.len() >= 10, "{label}: too few ticks {}", log.len());
        let first = &log[2];
        let last = &log[log.len() - 1];
        let total_frames: usize = log[2..].iter().map(|t| t.frames).sum();
        let output_secs = total_frames as f64 / 48_000.0;
        let source_secs = last.source_after - first.source_before;
        let actual_rate = source_secs / output_secs;
        assert!(
            (actual_rate - rate).abs() < 0.002,
            "{label}: actual_rate={actual_rate:.5} expected={rate:.5}"
        );
        engine.stop();
    }
}

#[tokio::test]
async fn stepping_seek_pause_resume_and_ab_loop_respond_immediately() {
    let engine = Engine::start_stepping(
        EngineConfig::default(),
        StepConfig {
            channels: 2,
            sample_rate: 48_000,
            buffer_frames: 2048,
            latency_frames: 2048,
            jitter_ms: 2,
        },
        None,
    );
    engine.set_volume(0.0);
    let mut events = engine.subscribe();
    let bytes = wav_with_rate(10.0, 44_100, true);
    engine
        .load(Input::Bytes(bytes), LoadOptions::default())
        .await
        .unwrap();

    tokio::time::sleep(Duration::from_millis(250)).await;
    engine.seek(4.5).unwrap();
    let after_seek = engine.position();
    assert!((after_seek - 4.5).abs() < 0.08, "after_seek={after_seek}");
    tokio::time::sleep(Duration::from_millis(120)).await;
    assert!(engine.position() >= after_seek);

    engine.pause();
    let frozen = engine.position();
    tokio::time::sleep(Duration::from_millis(180)).await;
    assert!(
        (engine.position() - frozen).abs() < 1e-6,
        "drifted while paused"
    );

    engine.play();
    let resumed = engine.position();
    assert!(resumed >= frozen - 1e-6);
    let resume_deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < resume_deadline && engine.position() <= frozen + 0.1 {
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let after_resume = engine.position();
    assert!(
        after_resume > frozen + 0.1,
        "after_resume={after_resume:.4} frozen={frozen:.4}"
    );

    engine.seek(0.4).unwrap();
    engine.set_ab_loop(Some(0.4), Some(0.85));
    let jumped = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if let Ok(Event::Seeked { position }) = events.recv().await
                && (position - 0.4).abs() < 0.05
            {
                return position;
            }
        }
    })
    .await
    .expect("ab loop did not fire");
    assert!((jumped - 0.4).abs() < 0.05);
    assert!(engine.position() < 0.85);
    engine.stop();
}
