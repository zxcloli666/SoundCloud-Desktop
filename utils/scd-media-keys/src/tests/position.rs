use super::*;

#[tokio::test]
async fn deck_duration_and_track_enrichment_refresh_os_metadata() {
    let harness = boot(false);
    let track = sample_track(1, "Plain", "Uploader", None, None, None, 100_000);
    harness.player.play(track, None, None);
    flush_tasks().await;
    harness.driver.take();

    let enriched = sample_track(
        1,
        "Plain",
        "Uploader",
        Some("https://i1.sndcdn.com/artworks-1-large.jpg"),
        None,
        Some("Enriched Album"),
        100_000,
    );
    harness.player.replace_track(enriched);
    flush_tasks().await;
    let ops = harness.driver.take();
    assert!(ops.contains(&Op::Metadata(TrackMetadata {
        title: "Plain".into(),
        artist: "Uploader".into(),
        album: Some("Enriched Album".into()),
        cover_url: Some("https://i1.sndcdn.com/artworks-1-t500x500.jpg".into()),
        duration: Some(Duration::from_secs(100)),
    })));

    harness.deck.set(PlayerDeck {
        file: Some("soundcloud:tracks:1".into()),
        copy: false,
        loading: false,
        duration: Some(102.5),
    });
    flush_tasks().await;
    let ops = harness.driver.take();
    assert!(ops.contains(&Op::Metadata(TrackMetadata {
        title: "Plain".into(),
        artist: "Uploader".into(),
        album: Some("Enriched Album".into()),
        cover_url: Some("https://i1.sndcdn.com/artworks-1-t500x500.jpg".into()),
        duration: Some(Duration::from_millis(102_500)),
    })));

    harness.handle.shutdown();
}

#[tokio::test(start_paused = true)]
async fn mpris_position_sync_ticks_every_2s_while_playing_and_resets_on_seek() {
    let harness = boot(true);
    let track = sample_track(1, "Clocked", "Artist", None, None, None, 180_000);
    harness.player.play(track, None, None);
    flush_tasks().await;
    assert_eq!(harness.driver.take().len(), 2);

    harness.player.set_clock(1.5, false);
    tokio::time::advance(Duration::from_millis(1900)).await;
    flush_tasks().await;
    assert!(harness.driver.snapshot().is_empty());

    harness.player.set_clock(2.0, false);
    tokio::time::advance(Duration::from_millis(200)).await;
    flush_tasks().await;
    assert_eq!(
        harness.driver.take(),
        vec![Op::Playback(PlaybackState::Playing {
            position: Some(Duration::from_secs(2)),
        })]
    );

    harness.player.seek(25.0);
    flush_tasks().await;
    assert_eq!(
        harness.driver.take(),
        vec![Op::Playback(PlaybackState::Playing {
            position: Some(Duration::from_secs(25)),
        })]
    );

    tokio::time::advance(Duration::from_millis(1900)).await;
    flush_tasks().await;
    assert!(harness.driver.snapshot().is_empty());

    harness.player.set_clock(27.0, false);
    tokio::time::advance(Duration::from_millis(200)).await;
    flush_tasks().await;
    assert_eq!(
        harness.driver.take(),
        vec![Op::Playback(PlaybackState::Playing {
            position: Some(Duration::from_secs(27)),
        })]
    );

    harness.player.pause();
    flush_tasks().await;
    assert_eq!(
        harness.driver.take(),
        vec![Op::Playback(PlaybackState::Paused {
            position: Some(Duration::from_secs(27)),
        })]
    );

    tokio::time::advance(Duration::from_secs(10)).await;
    flush_tasks().await;
    assert!(harness.driver.snapshot().is_empty());

    harness.player.resume();
    flush_tasks().await;
    harness.driver.take();

    harness.player.set_clock(29.0, false);
    tokio::time::advance(Duration::from_secs(2)).await;
    flush_tasks().await;
    assert_eq!(
        harness.driver.take(),
        vec![Op::Playback(PlaybackState::Playing {
            position: Some(Duration::from_secs(29)),
        })]
    );

    harness.handle.shutdown();
}

#[tokio::test(start_paused = true)]
async fn non_mpris_driver_only_updates_on_state_changes() {
    let harness = boot(false);
    let track = sample_track(1, "Quiet", "Artist", None, None, None, 180_000);
    harness.player.play(track, None, None);
    flush_tasks().await;
    assert_eq!(harness.driver.take().len(), 2);

    harness.player.set_clock(5.0, false);
    tokio::time::advance(Duration::from_secs(10)).await;
    flush_tasks().await;
    assert!(harness.driver.snapshot().is_empty());

    harness.player.seek(45.0);
    flush_tasks().await;
    assert_eq!(
        harness.driver.take(),
        vec![Op::Playback(PlaybackState::Playing {
            position: Some(Duration::from_secs(45)),
        })]
    );

    harness.handle.shutdown();
}
