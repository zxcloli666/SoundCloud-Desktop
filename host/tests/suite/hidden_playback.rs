use crate::common;
use crate::hidden_playback_support;

use std::sync::atomic::Ordering;
use std::time::Duration;

use common::{eventually, next};
use hidden_playback_support::server::{track_json, urn};
use hidden_playback_support::{
    assert_silent, show_main, sign_in_and_open_hidden_main, slice_val, spawn_visual_counter,
    start_media_host, wait_binary,
};
use sc_audio::Engine;
use sc_cache::Cache;
use sc_lyrics::ACTIVE_KEY;
use sc_palette::Palette;
use sc_player::{CLOCK_KEY, Player, RepeatMode};
use sc_scrobble::Scrobbler;
use sc_video::Video;
use scd_host::UI_PLAYER_TRACK_KEY;
use serde_json::json;
use tokio::time::Instant;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn composed_hidden_playback_keeps_audio_features_alive_with_zero_drawing() {
    let (fixture, server) =
        start_media_host(&[(1, 31.0), (2, 2.0), (3, 2.0), (4, 20.0)], &[3, 4]).await;
    let cookie = fixture.login().await;
    let app = fixture.host.app().clone();
    let (player, engine) = (app.state::<Player>().clone(), app.state::<Engine>().clone());
    let (cache, palette, video, scrobbler) = (
        app.state::<Cache>().clone(),
        app.state::<Palette>().clone(),
        app.state::<Video>().clone(),
        app.state::<Scrobbler>().clone(),
    );
    let mut main = sign_in_and_open_hidden_main(&fixture, &cookie).await;
    scrobbler.connect_listenbrainz_token("tkn").await.unwrap();
    fixture
        .rpc(
            &cookie,
            "settings.patch",
            json!({ "crossfade_sec": 1, "autoplay": true, "video_enabled": true }),
        )
        .await;
    fixture
        .rpc(&cookie, "video.set_env", json!({ "h264": true }))
        .await;
    fixture
        .rpc(
            &cookie,
            "video.claim",
            json!({ "id": "bg", "host": "player-background" }),
        )
        .await;

    let (visual_changes, counter_task) = spawn_visual_counter(&app);
    engine.set_eq(true, &[0.0; 10], None);
    player.set_rate(2.0);
    let t1 = track_json(&server.base, 1, 31.0);
    let t2 = track_json(&server.base, 2, 2.0);
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": t1, "queue": [track_json(&server.base, 1, 31.0), t2] }),
        )
        .await;
    eventually("track 1 audio cached and playing", || {
        let (cache, engine) = (cache.clone(), engine.clone());
        async move { cache.is_cached(&urn(1)) && engine.is_playing() }
    })
    .await;
    fixture
        .rpc(
            &cookie,
            "cache.save_offline",
            json!({ "urn": urn(1), "refetch": false }),
        )
        .await;
    eventually("listenbrainz single scrobble", || {
        let server = server.clone();
        async move {
            server
                .hits_exact("POST", "/1/submit-listens")
                .iter()
                .any(|h| h.body.contains("\"listen_type\":\"single\""))
        }
    })
    .await;
    assert!(cache.is_pinned(&urn(1)));
    assert!(!engine.spectrum_running());

    player.seek(29.2);
    eventually("crossfade to track 2", || {
        let player = player.clone();
        async move { player.current().is_some_and(|t| t.id == 2) }
    })
    .await;
    eventually("wave top-up and advance to track 4", || {
        let (player, engine) = (player.clone(), engine.clone());
        async move {
            let q = player.queue().tracks;
            q.iter().any(|u| u == &urn(3))
                && player.current().is_some_and(|t| t.id == 4)
                && engine.is_playing()
        }
    })
    .await;
    eventually("track 4 video warmed while hidden", || {
        let video = video.clone();
        let url = format!("{}/video/4.mp4", server.base);
        async move { video.cache().cached_name(&url).is_some() }
    })
    .await;
    player.sleep_for(Duration::from_millis(250));
    eventually("sleep timer pauses playback", || {
        let (player, engine) = (player.clone(), engine.clone());
        async move { !player.now().playing && !engine.is_playing() }
    })
    .await;
    eventually("history and taste events recorded", || {
        let server = server.clone();
        async move {
            server.hits_exact("POST", "/history").len() >= 3
                && !server.hits_exact("POST", "/events").is_empty()
        }
    })
    .await;

    assert_eq!(visual_changes.load(Ordering::SeqCst), 0);
    assert_eq!(server.count_prefix("/covers"), 0);
    assert_eq!(server.count_prefix("/lyrics/"), 0);
    assert!(server.count_prefix("/video/") >= 1);
    assert!(!engine.spectrum_running());
    assert_silent(&mut main, Duration::from_millis(100)).await;
    counter_task.abort();

    let video_hits_before_show = server.count_prefix("/video/");
    player.reset_rate();
    player.resume();
    show_main(&fixture, &mut main).await;
    assert_eq!(next(&mut main).await["type"], "snapshot");
    eventually("clock caught up", || {
        let app = app.clone();
        async move { slice_val(&app, CLOCK_KEY)["playing"] == true }
    })
    .await;
    eventually("palette caught up", || {
        let palette = palette.clone();
        async move {
            palette
                .current()
                .and_then(|p| p.cover)
                .and_then(|c| c.accent)
                .is_some()
        }
    })
    .await;
    eventually("lyrics caught up", || {
        let app = app.clone();
        async move {
            slice_val(&app, ACTIVE_KEY)["track"] == urn(4)
                && slice_val(&app, ACTIVE_KEY)["line"].as_u64().is_some()
        }
    })
    .await;
    eventually("video caught up", || {
        let video = video.clone();
        async move {
            video.now().track.as_deref() == Some(urn(4).as_str())
                && video.now().src.is_some()
                && video.sync().playing
        }
    })
    .await;
    eventually("ui.player_track caught up", || {
        let app = app.clone();
        async move { slice_val(&app, UI_PLAYER_TRACK_KEY)["urn"] == urn(4) }
    })
    .await;
    assert!(server.count_prefix("/covers") >= 1);
    assert!(server.count_prefix("/lyrics/") >= 1);
    assert_eq!(server.count_prefix("/video/"), video_hits_before_show);
    let _ = wait_binary(&mut main).await;
    assert!(engine.spectrum_running());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore]
async fn soak_ten_minutes_hidden_playback() {
    let (fixture, server) = start_media_host(&[(1, 10.0), (2, 10.0), (3, 10.0)], &[]).await;
    let cookie = fixture.login().await;
    let app = fixture.host.app().clone();
    let (player, engine, palette) = (
        app.state::<Player>().clone(),
        app.state::<Engine>().clone(),
        app.state::<Palette>().clone(),
    );
    let mut main = sign_in_and_open_hidden_main(&fixture, &cookie).await;
    fixture
        .rpc(&cookie, "settings.patch", json!({ "crossfade_sec": 1 }))
        .await;

    let (visual_changes, counter_task) = spawn_visual_counter(&app);
    let list = vec![
        track_json(&server.base, 1, 10.0),
        track_json(&server.base, 2, 10.0),
        track_json(&server.base, 3, 10.0),
    ];
    player.set_repeat(RepeatMode::All);
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": list[0], "queue": list }),
        )
        .await;

    let start = Instant::now();
    let (mut transitions, mut last_seq) = (0usize, 0u64);
    while start.elapsed() < Duration::from_secs(600) {
        tokio::time::sleep(Duration::from_secs(2)).await;
        let now = player.now();
        assert!(now.playing, "playback stopped during soak");
        if now.play_seq != last_seq {
            last_seq = now.play_seq;
            transitions += 1;
        }
        assert_eq!(visual_changes.load(Ordering::SeqCst), 0);
        assert_eq!(server.count_prefix("/covers"), 0);
        assert_eq!(server.count_prefix("/lyrics/"), 0);
        assert!(!engine.spectrum_running());
    }
    assert!(transitions >= 50, "too few transitions: {transitions}");
    assert_silent(&mut main, Duration::from_millis(120)).await;
    counter_task.abort();

    show_main(&fixture, &mut main).await;
    assert_eq!(next(&mut main).await["type"], "snapshot");
    eventually("catch up after 10m soak", || {
        let (app, palette) = (app.clone(), palette.clone());
        async move {
            slice_val(&app, CLOCK_KEY)["playing"] == true
                && palette
                    .current()
                    .and_then(|p| p.cover)
                    .and_then(|c| c.accent)
                    .is_some()
                && slice_val(&app, ACTIVE_KEY)["line"].as_u64().is_some()
        }
    })
    .await;
}
