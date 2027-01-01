use super::*;

async fn rendered_level(normalize: bool, moment: bool) -> f32 {
    let engine = Engine::start_stepping(EngineConfig::default(), STEP, None);
    let mut reference = engine.master().attach_reference().unwrap();
    engine.set_normalization(normalize);
    engine.set_volume(0.8);
    let input = Input::Bytes(wav(4.0, 440.0, 0.8).into());
    if moment {
        let request = PreviewRequest {
            volume: 0.8,
            generation: 1,
            start_ms: 500,
            fade_in_ms: 0,
            crossfade_ms: 0,
            end_ms: None,
            report: true,
        };
        engine
            .preview()
            .play_track(input, request, Some("track"))
            .await
            .unwrap();
    } else {
        engine.load(input, LoadOptions::default()).await.unwrap();
    }
    drain(&mut reference);
    let _ = collect_samples(&mut reference, 8_000).await;
    rms(&collect_samples(&mut reference, 16_000).await)
}

#[tokio::test]
async fn moment_follows_main_normalization_setting() {
    for normalize in [true, false] {
        let track = rendered_level(normalize, false).await;
        let moment = rendered_level(normalize, true).await;
        assert!(
            track > 0.05 && (moment / track - 1.0).abs() < 0.03,
            "{normalize}: {track} vs {moment}"
        );
    }
}

#[tokio::test]
async fn moment_stream_applies_cached_normalization_gain() {
    let dir = std::env::temp_dir().join(format!(
        "sc-audio-moment-stream-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let wav_bytes = wav(4.0, 440.0, 0.04);
    let file_path = dir.join("quiet.wav");
    std::fs::write(&file_path, &wav_bytes).unwrap();

    let engine = Engine::start_stepping(
        EngineConfig {
            cache_dir: Some(dir.clone()),
            silent: true,
        },
        STEP,
        None,
    );
    let mut reference = engine.master().attach_reference().unwrap();
    engine.set_normalization(true);
    engine.set_volume(0.8);
    engine
        .load(
            Input::Bytes(wav_bytes.into()),
            LoadOptions {
                cache_key: Some("stream-track".into()),
                ..LoadOptions::default()
            },
        )
        .await
        .unwrap();
    drain(&mut reference);
    let _ = collect_samples(&mut reference, 8_000).await;
    let track = rms(&collect_samples(&mut reference, 16_000).await);
    engine.stop();

    let request = PreviewRequest {
        volume: 0.8,
        generation: 1,
        start_ms: 0,
        fade_in_ms: 0,
        crossfade_ms: 0,
        end_ms: None,
        report: true,
    };
    engine
        .preview()
        .play_track(
            Input::file_stream(&file_path).unwrap(),
            request,
            Some("stream-track"),
        )
        .await
        .unwrap();
    drain(&mut reference);
    let _ = collect_samples(&mut reference, 8_000).await;
    let stream_moment = rms(&collect_samples(&mut reference, 16_000).await);

    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        track > 0.05 && (stream_moment / track - 1.0).abs() < 0.05,
        "stream moment {stream_moment} vs normalized track {track}"
    );
}

#[tokio::test]
async fn moment_uses_latest_gain_when_decode_finishes() {
    for (before, after, fade) in [(0.0, 1.0, 300), (1.0, 0.0, 0)] {
        let engine = Engine::start_stepping(EngineConfig::default(), STEP, None);
        let mut reference = engine.master().attach_reference().unwrap();
        let request = PreviewRequest {
            volume: before,
            generation: 1,
            start_ms: 0,
            fade_in_ms: fade,
            crossfade_ms: 0,
            end_ms: None,
            report: true,
        };
        let input = Input::Bytes(wav(4.0, 440.0, 0.8).into());
        let volume = std::sync::atomic::AtomicU64::new(before.to_bits());
        let preview = engine.preview();
        let play = preview.play_with_volume(input, request, Some("track"), || {
            f64::from_bits(volume.load(std::sync::atomic::Ordering::Relaxed))
        });
        tokio::pin!(play);
        std::future::poll_fn(|cx| {
            assert!(std::future::Future::poll(play.as_mut(), cx).is_pending());
            std::task::Poll::Ready(())
        })
        .await;
        volume.store(f64::to_bits(after), std::sync::atomic::Ordering::Relaxed);
        play.await.unwrap();
        let samples = collect_samples(&mut reference, 36_000).await;
        if after == 0.0 {
            assert!(samples.iter().all(|sample| sample.abs() < 0.0001));
        } else {
            assert!(rms(&samples[28_000..]) > 0.05);
        }
    }
}

#[tokio::test]
async fn muted_preview_stops_even_when_a_fade_is_requested() {
    let engine = Engine::start_stepping(EngineConfig::default(), STEP, None);
    let preview = engine.preview();
    let request = PreviewRequest {
        volume: 0.0,
        generation: 1,
        start_ms: 0,
        fade_in_ms: 200,
        crossfade_ms: 0,
        end_ms: None,
        report: true,
    };
    let input = Input::Bytes(wav(4.0, 440.0, 0.8).into());
    preview.play(input, request).await.unwrap();
    assert!(preview.position_ms().is_some());
    preview.stop(200, 1);
    assert!(preview.position_ms().is_none());
}

#[tokio::test]
async fn stop_after_decode_prevents_preview_from_starting() {
    let engine = Engine::start_stepping(EngineConfig::default(), STEP, None);
    engine.set_normalization(true);
    let preview = engine.preview();
    for generation in [0, 7] {
        let request = PreviewRequest {
            volume: 0.8,
            generation: 7,
            start_ms: 500,
            fade_in_ms: 0,
            crossfade_ms: 0,
            end_ms: None,
            report: true,
        };
        let input = Input::Bytes(wav(4.0, 440.0, 0.8).into());
        let started = preview
            .play_with_volume(input, request, Some("track"), || {
                preview.stop(0, generation);
                0.8
            })
            .await
            .unwrap();
        assert_eq!(started, 0);
        assert!(preview.position_ms().is_none());
    }
}
