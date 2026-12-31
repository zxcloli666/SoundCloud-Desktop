use std::path::PathBuf;
use std::time::{Duration, Instant};

use tokio::sync::broadcast::Receiver;
use tokio::time::{sleep, timeout};

use super::cache::AnalysisCache;
use super::normalization::read_cached_gain;
#[cfg(feature = "decode-opus")]
use super::stream_test_helpers::opus_bytes;
use super::stream_test_helpers::{
    MockStream, ffmpeg_path, find_top_level_box, m4a_faststart_60s, m4a_moov_end_30s, mp3_60s,
};
use crate::master::Reference;
use crate::testing::wav;
use crate::{Engine, EngineConfig, Event, Input, LoadOptions, StartAt, StepConfig};

const WAIT: Duration = Duration::from_secs(15);
const STEP: StepConfig = StepConfig {
    channels: 2,
    sample_rate: 48_000,
    buffer_frames: 512,
    latency_frames: 0,
    jitter_ms: 0,
};

fn rms(samples: &[f32]) -> f32 {
    let sum: f32 = samples.iter().map(|s| s * s).sum();
    (sum / samples.len().max(1) as f32).sqrt()
}

fn peak(samples: &[f32]) -> f32 {
    samples
        .iter()
        .fold(0.0f32, |acc, sample| acc.max(sample.abs()))
}

fn drain_ref(reference: &mut Reference) {
    let mut scratch = [0.0f32; 4096];
    while reference.read(&mut scratch) > 0 {}
}

async fn collect_samples(reference: &mut Reference, wanted: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(wanted);
    let mut buf = [0.0f32; 2048];
    timeout(WAIT, async {
        while out.len() < wanted {
            let n = reference.read(&mut buf);
            if n > 0 {
                let take = n.min(wanted - out.len());
                out.extend_from_slice(&buf[..take]);
            } else {
                sleep(Duration::from_millis(5)).await;
            }
        }
    })
    .await
    .expect("timed out collecting PCM");
    out
}

async fn next_event(events: &mut Receiver<Event>, wanted: impl Fn(&Event) -> bool) -> Event {
    timeout(WAIT, async {
        loop {
            let event = events.recv().await.unwrap();
            if wanted(&event) {
                return event;
            }
        }
    })
    .await
    .expect("expected event did not arrive")
}

async fn wait_until(check: impl Fn() -> bool) -> bool {
    timeout(WAIT, async {
        while !check() {
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .is_ok()
}

fn stepping_engine(cache_dir: Option<PathBuf>) -> (Engine, Reference) {
    let engine = Engine::start_stepping(
        EngineConfig {
            cache_dir,
            silent: true,
        },
        STEP,
        None,
    );
    let reference = engine.master().attach_reference().unwrap();
    engine.set_volume(0.8);
    engine.set_normalization(false);
    (engine, reference)
}

#[tokio::test]
async fn m4a_faststart_plays_after_reading_under_128kib() {
    if ffmpeg_path().is_none() {
        return;
    }
    let data = m4a_faststart_60s();
    assert!(data.len() > 1_000_000, "fixture too small: {}", data.len());
    let stream = MockStream::new(data);
    stream.block_after(112 * 1024);
    let (engine, mut reference) = stepping_engine(None);

    let loaded = engine
        .load(Input::Stream(stream.clone()), LoadOptions::default())
        .await
        .unwrap();
    assert!(
        (loaded.duration.unwrap() - 60.0).abs() < 0.5,
        "{:?}",
        loaded.duration
    );

    drain_ref(&mut reference);
    let _ = collect_samples(&mut reference, 2_000).await;
    let samples = collect_samples(&mut reference, 8_000).await;
    let level = rms(&samples);
    assert!(level > 0.02, "expected audible PCM, got rms={level}");

    let bytes_read = stream.total_bytes_read();
    let max_offset = stream
        .reads()
        .iter()
        .map(|(off, len)| off + *len as u64)
        .max()
        .unwrap_or(0);
    eprintln!(
        "m4a +faststart: read {bytes_read} bytes, max_offset {max_offset} / {} bytes (rms={level:.4})",
        stream.data_len()
    );
    assert!(
        bytes_read < 128 * 1024 && max_offset <= 128 * 1024,
        "read {bytes_read} bytes (max_offset {max_offset}) out of {} (limit 131072)",
        stream.data_len()
    );
    stream.resume_delivery();
}

#[tokio::test]
async fn m4a_moov_at_end_jumps_to_tail_and_plays() {
    if ffmpeg_path().is_none() {
        return;
    }
    let data = m4a_moov_end_30s();
    let moov_pos = find_top_level_box(&data, b"moov").expect("missing moov box");
    assert!(
        moov_pos > data.len() / 2,
        "expected moov at end, got {moov_pos} / {}",
        data.len()
    );
    let stream = MockStream::new(data);
    let (engine, mut reference) = stepping_engine(None);

    let loaded = engine
        .load(Input::Stream(stream.clone()), LoadOptions::default())
        .await
        .unwrap();
    assert!(
        (loaded.duration.unwrap() - 30.0).abs() < 0.5,
        "{:?}",
        loaded.duration
    );

    drain_ref(&mut reference);
    let _ = collect_samples(&mut reference, 2_000).await;
    let samples = collect_samples(&mut reference, 8_000).await;
    assert!(rms(&samples) > 0.02, "rms={}", rms(&samples));

    let reads = stream.reads();
    let tail_read_idx = reads
        .iter()
        .position(|(offset, _)| *offset as usize >= moov_pos.saturating_sub(64))
        .expect("never jumped to tail for moov");
    let has_mdat_read_after = reads[tail_read_idx + 1..]
        .iter()
        .any(|(offset, _)| *offset < (stream.data_len() / 4) as u64);
    assert!(
        has_mdat_read_after,
        "did not return to mdat start after reading tail moov"
    );
    assert!(
        stream.total_bytes_read() < stream.data_len() / 2,
        "read too much: {} / {}",
        stream.total_bytes_read(),
        stream.data_len()
    );
}

async fn assert_mid_stream_seek(
    data: Vec<u8>,
    target_secs: f64,
    expected_duration: Option<Duration>,
) {
    let len = data.len() as u64;
    let stream = match expected_duration {
        Some(dur) => MockStream::with_expected_duration(data, dur),
        None => MockStream::new(data),
    };
    let (engine, mut reference) = stepping_engine(None);

    engine
        .load(Input::Stream(stream.clone()), LoadOptions::default())
        .await
        .unwrap();
    drain_ref(&mut reference);
    let _ = collect_samples(&mut reference, 2_000).await;
    let initial = collect_samples(&mut reference, 8_000).await;
    assert!(rms(&initial) > 0.02, "initial rms={}", rms(&initial));

    let current_max = stream
        .reads()
        .iter()
        .map(|(off, n)| off + *n as u64)
        .max()
        .unwrap_or(0);
    stream.block_after(current_max + 16_384);
    sleep(Duration::from_millis(80)).await;

    let seek_start = Instant::now();
    engine.seek(target_secs).unwrap();
    let seek_elapsed = seek_start.elapsed();
    assert!(
        seek_elapsed < Duration::from_millis(500),
        "seek blocked for {seek_elapsed:?}"
    );

    stream.resume_delivery();
    assert!(
        wait_until(|| stream
            .reads()
            .iter()
            .any(|(off, _)| *off >= len / 4 && *off <= len * 3 / 4))
        .await,
        "seek did not issue a read_at near 50% of {len} bytes"
    );

    drain_ref(&mut reference);
    let _ = collect_samples(&mut reference, 4_000).await;
    let after_seek = collect_samples(&mut reference, 12_000).await;
    assert!(
        rms(&after_seek) > 0.02,
        "expected non-zero PCM after seek, rms={}",
        rms(&after_seek)
    );
    assert!(
        engine.position() >= target_secs - 0.1,
        "position did not land at {target_secs}: {}",
        engine.position()
    );
}

#[tokio::test]
async fn mid_stream_seek_jumps_for_m4a_mp3_and_opus() {
    #[cfg(feature = "decode-opus")]
    {
        let opus = opus_bytes(20, 0.4);
        assert_mid_stream_seek(opus, 10.0, Some(Duration::from_secs(20))).await;
    }

    if ffmpeg_path().is_some() {
        assert_mid_stream_seek(m4a_faststart_60s(), 30.0, None).await;
        assert_mid_stream_seek(mp3_60s(), 30.0, None).await;
    }
}

#[tokio::test]
async fn mid_stream_seek_preempts_blocked_read_with_cancel() {
    #[cfg(feature = "decode-opus")]
    let data = opus_bytes(20, 0.4);
    #[cfg(not(feature = "decode-opus"))]
    let data = wav(20.0, 440.0, 0.4).to_vec();
    let stream = MockStream::with_expected_duration(data, Duration::from_secs(20));
    let (engine, mut reference) = stepping_engine(None);

    engine
        .load(Input::Stream(stream.clone()), LoadOptions::default())
        .await
        .unwrap();
    drain_ref(&mut reference);
    let _ = collect_samples(&mut reference, 4_000).await;

    stream.pause_delivery();
    assert!(
        wait_until(|| stream.blocked_readers() >= 1).await,
        "decode thread never blocked in read_at"
    );

    engine.seek(10.0).unwrap();
    assert!(
        wait_until(|| stream.cancelled_reads() >= 1).await,
        "blocked read_at was not cancelled by seek"
    );

    stream.resume_delivery();
    drain_ref(&mut reference);
    let _ = collect_samples(&mut reference, 4_000).await;
    let resumed = collect_samples(&mut reference, 12_000).await;
    assert!(rms(&resumed) > 0.05);
}

#[tokio::test]
async fn underrun_outputs_silence_freezes_clock_and_resumes_cleanly() {
    let data = wav(10.0, 440.0, 0.4).to_vec();
    let stream = MockStream::with_expected_duration(data, Duration::from_secs(10));
    stream.block_after(160_000);
    let (engine, mut reference) = stepping_engine(None);
    let mut events = engine.subscribe();

    engine
        .load(Input::Stream(stream.clone()), LoadOptions::default())
        .await
        .unwrap();
    let initial = collect_samples(&mut reference, 6_000).await;
    assert!(rms(&initial) > 0.05);

    let entered_buffering = wait_until(|| engine.is_buffering()).await;
    assert!(
        entered_buffering,
        "stream never entered buffering on underrun"
    );

    drain_ref(&mut reference);
    let frozen_pos = engine.position();
    sleep(Duration::from_millis(2_300)).await;
    let during_buffering = collect_samples(&mut reference, 4_000).await;
    assert!(
        peak(&during_buffering) < 1e-4,
        "expected silence while buffering, peak={}",
        peak(&during_buffering)
    );
    assert!(
        (engine.position() - frozen_pos).abs() < 0.03,
        "clock drifted during buffering: {frozen_pos} -> {}",
        engine.position()
    );

    while let Ok(ev) = events.try_recv() {
        assert!(
            !matches!(ev, Event::Ended { .. } | Event::DeviceLost),
            "unexpected event during buffering: {ev:?}"
        );
    }

    stream.resume_delivery();
    assert!(
        wait_until(|| !engine.is_buffering()).await,
        "stream never left buffering after resuming delivery"
    );
    drain_ref(&mut reference);
    let resumed = collect_samples(&mut reference, 12_000).await;
    assert!(rms(&resumed) > 0.05, "audio did not resume after underrun");
    assert!(
        wait_until(|| engine.position() > frozen_pos + 0.2).await,
        "clock did not resume advancing: {frozen_pos} -> {}",
        engine.position()
    );
}

#[tokio::test]
async fn fatal_mid_stream_error_emits_error_not_ended() {
    #[cfg(feature = "decode-opus")]
    let (data, fail_at) = (opus_bytes(10, 0.4), 16_384);
    #[cfg(not(feature = "decode-opus"))]
    let (data, fail_at) = (wav(10.0, 440.0, 0.4).to_vec(), 512 * 1024);
    let stream = MockStream::with_expected_duration(data, Duration::from_secs(10));
    stream.fail_after(fail_at, "network stream died");
    let engine = Engine::start(EngineConfig {
        cache_dir: None,
        silent: true,
    });
    engine.set_volume(0.0);
    engine.set_normalization(false);
    let mut events = engine.subscribe();

    engine
        .load(Input::Stream(stream), LoadOptions::default())
        .await
        .unwrap();

    let ev = next_event(&mut events, |e| {
        matches!(e, Event::Error { .. } | Event::Ended { .. })
    })
    .await;
    match ev {
        Event::Error { message } => {
            assert!(
                message.contains("network stream died"),
                "unexpected error message: {message}"
            );
        }
        other => panic!("expected Event::Error, got {other:?}"),
    }
}

#[tokio::test]
async fn chunked_streams_without_length_play_progressively() {
    let fmp4 = include_bytes!("fixtures/fragmented.m4a").to_vec();
    let mut cases: Vec<(&str, Vec<u8>, Option<Duration>)> =
        vec![("fmp4", fmp4, Some(Duration::from_secs(3)))];
    #[cfg(feature = "decode-opus")]
    cases.insert(
        0,
        ("opus", opus_bytes(4, 0.4), Some(Duration::from_secs(4))),
    );
    if ffmpeg_path().is_some() {
        cases.push(("mp3", mp3_60s(), None));
    }

    for (label, data, expected) in cases {
        let len = data.len() as u64;
        let stream = MockStream::chunked(data, expected);
        let (engine, mut reference) = stepping_engine(None);

        engine
            .load(Input::Stream(stream.clone()), LoadOptions::default())
            .await
            .unwrap_or_else(|e| panic!("{label} chunked load failed: {e}"));
        drain_ref(&mut reference);
        let _ = collect_samples(&mut reference, 2_000).await;
        let samples = collect_samples(&mut reference, 8_000).await;
        assert!(
            rms(&samples) > 0.03,
            "{label} chunked produced silence: rms={}",
            rms(&samples)
        );
        let max_offset = stream
            .reads()
            .iter()
            .map(|(off, _)| *off)
            .max()
            .unwrap_or(0);
        if len > 256 * 1024 {
            assert!(
                max_offset < len / 2,
                "{label} chunked seeked toward EOF: max_offset={max_offset} / {len}"
            );
        }
    }
}

#[tokio::test]
async fn deferred_normalization_updates_gain_smoothly_and_writes_cache() {
    let dir = std::env::temp_dir().join(format!("sc-audio-deferred-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let quiet = wav(10.0, 440.0, 0.03);
    let final_path = dir.join("track.wav");
    std::fs::write(&final_path, &quiet).unwrap();

    let stream = MockStream::new(quiet.to_vec());
    let cache_dir = dir.join("cache");
    std::fs::create_dir_all(&cache_dir).unwrap();
    let cache = AnalysisCache::new(cache_dir.clone(), "stream-track-1".into());

    let (engine, mut reference) = stepping_engine(Some(cache_dir));
    engine.set_normalization(true);

    engine
        .load(
            Input::Stream(stream.clone()),
            LoadOptions {
                start_paused: false,
                cache_key: Some("stream-track-1".into()),
                crossfade: None,
            },
        )
        .await
        .unwrap();

    assert_eq!(read_cached_gain(&cache), None);
    drain_ref(&mut reference);
    let _ = collect_samples(&mut reference, 4_000).await;
    let rms_before = rms(&collect_samples(&mut reference, 8_000).await);
    assert!(rms_before > 0.005, "rms_before={rms_before}");

    stream.complete(final_path);
    assert!(
        wait_until(|| read_cached_gain(&cache).is_some()).await,
        "deferred normalization never wrote .gain cache"
    );
    let cached = read_cached_gain(&cache).unwrap();
    assert!(cached > 2.0, "expected boost gain, got {cached}");

    drain_ref(&mut reference);
    let _ = collect_samples(&mut reference, 8_000).await;
    let rms_after = rms(&collect_samples(&mut reference, 8_000).await);
    assert!(
        rms_after > rms_before * 2.0,
        "expected boosted RMS after deferred normalization: before={rms_before}, after={rms_after}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn load_at_starts_stream_directly_at_offset() {
    #[cfg(feature = "decode-opus")]
    let data = opus_bytes(20, 0.4);
    #[cfg(not(feature = "decode-opus"))]
    let data = wav(20.0, 440.0, 0.4).to_vec();
    let len = data.len() as u64;
    let stream = MockStream::with_expected_duration(data, Duration::from_secs(20));
    let (engine, mut reference) = stepping_engine(None);

    engine
        .load_at(
            Input::Stream(stream.clone()),
            LoadOptions::default(),
            StartAt::Required(Duration::from_secs(10)),
        )
        .await
        .unwrap();
    let samples = collect_samples(&mut reference, 6_000).await;
    assert!(rms(&samples) > 0.05);
    assert!(
        engine.position() >= 9.9,
        "expected position near 10s, got {}",
        engine.position()
    );
    assert!(
        stream
            .reads()
            .iter()
            .any(|(off, _)| *off >= len / 4 && *off <= len * 3 / 4),
        "load_at did not jump into the middle of the stream"
    );
}
