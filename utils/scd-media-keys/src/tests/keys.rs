use super::*;

#[tokio::test]
async fn state_and_keys_round_trip_through_driver_seam_and_player_slice() {
    let harness = boot(false);
    let track1 = sample_track(
        1,
        "First Song",
        "Artist One",
        Some("https://i1.sndcdn.com/artworks-1-large.jpg"),
        None,
        Some("Album One"),
        90_000,
    );
    let track2 = sample_track(
        2,
        "Second Song",
        "Artist Two",
        None,
        Some("https://i1.sndcdn.com/avatars-2-large.jpg"),
        None,
        120_000,
    );

    harness.player.play(
        track1.clone(),
        Some(vec![track1.clone(), track2.clone()]),
        None,
    );
    flush_tasks().await;

    let ops = harness.driver.take();
    assert_eq!(
        ops,
        vec![
            Op::Metadata(TrackMetadata {
                title: "First Song".into(),
                artist: "Artist One".into(),
                album: Some("Album One".into()),
                cover_url: Some("https://i1.sndcdn.com/artworks-1-t500x500.jpg".into()),
                duration: Some(Duration::from_secs(90)),
            }),
            Op::Playback(PlaybackState::Playing {
                position: Some(Duration::ZERO),
            }),
        ]
    );

    harness.events_tx.send(MediaKeyEvent::Pause).unwrap();
    flush_tasks().await;
    assert_eq!(
        harness.app.store().get(NOW_KEY).unwrap().value["playing"],
        false
    );
    assert_eq!(
        harness.driver.take(),
        vec![Op::Playback(PlaybackState::Paused {
            position: Some(Duration::ZERO),
        })]
    );

    harness.events_tx.send(MediaKeyEvent::Play).unwrap();
    flush_tasks().await;
    assert_eq!(
        harness.app.store().get(NOW_KEY).unwrap().value["playing"],
        true
    );
    assert_eq!(
        harness.driver.take(),
        vec![Op::Playback(PlaybackState::Playing {
            position: Some(Duration::ZERO),
        })]
    );

    harness.events_tx.send(MediaKeyEvent::Toggle).unwrap();
    flush_tasks().await;
    assert!(!harness.player.now().playing);
    harness.driver.take();

    harness.events_tx.send(MediaKeyEvent::Toggle).unwrap();
    flush_tasks().await;
    assert!(harness.player.now().playing);
    harness.driver.take();

    harness.events_tx.send(MediaKeyEvent::Stop).unwrap();
    flush_tasks().await;
    assert!(!harness.player.now().playing);
    harness.driver.take();

    harness
        .events_tx
        .send(MediaKeyEvent::Seek(Duration::from_secs(30)))
        .unwrap();
    flush_tasks().await;
    assert!((harness.player.position() - 30.0).abs() < 0.05);
    assert_eq!(
        harness.driver.take(),
        vec![Op::Playback(PlaybackState::Paused {
            position: Some(Duration::from_secs(30)),
        })]
    );

    harness
        .events_tx
        .send(MediaKeyEvent::SeekRelative(10.0))
        .unwrap();
    flush_tasks().await;
    assert!((harness.player.position() - 40.0).abs() < 0.05);
    harness.driver.take();

    harness
        .events_tx
        .send(MediaKeyEvent::SeekRelative(-10.0))
        .unwrap();
    flush_tasks().await;
    assert!((harness.player.position() - 30.0).abs() < 0.05);
    harness.driver.take();

    harness
        .events_tx
        .send(MediaKeyEvent::SeekRelative(500.0))
        .unwrap();
    flush_tasks().await;
    assert!((harness.player.position() - 90.0).abs() < 0.05);
    harness.driver.take();

    harness
        .events_tx
        .send(MediaKeyEvent::SeekRelative(-500.0))
        .unwrap();
    flush_tasks().await;
    assert!(harness.player.position() < 0.05);
    harness.driver.take();

    harness.events_tx.send(MediaKeyEvent::Next).unwrap();
    flush_tasks().await;
    assert_eq!(
        harness.app.store().get(NOW_KEY).unwrap().value["track"],
        "soundcloud:tracks:2"
    );
    let ops = harness.driver.take();
    assert_eq!(
        ops,
        vec![
            Op::Metadata(TrackMetadata {
                title: "Second Song".into(),
                artist: "Artist Two".into(),
                album: None,
                cover_url: Some("https://i1.sndcdn.com/avatars-2-t500x500.jpg".into()),
                duration: Some(Duration::from_secs(120)),
            }),
            Op::Playback(PlaybackState::Playing {
                position: Some(Duration::ZERO),
            }),
        ]
    );

    harness.events_tx.send(MediaKeyEvent::Previous).unwrap();
    flush_tasks().await;
    assert_eq!(
        harness.app.store().get(NOW_KEY).unwrap().value["track"],
        "soundcloud:tracks:1"
    );
    harness.driver.take();

    let mut shell_rx = harness.handle.shell_events();
    harness.events_tx.send(MediaKeyEvent::Raise).unwrap();
    harness.events_tx.send(MediaKeyEvent::Quit).unwrap();
    flush_tasks().await;
    assert_eq!(shell_rx.try_recv().unwrap(), MediaShellEvent::Raise);
    assert_eq!(shell_rx.try_recv().unwrap(), MediaShellEvent::Quit);
    assert_eq!(
        *harness.shell_events.lock().unwrap(),
        vec![MediaShellEvent::Raise, MediaShellEvent::Quit]
    );

    harness.handle.attach_window(777);
    assert_eq!(harness.driver.take(), vec![Op::AttachWindow(777)]);

    harness.handle.shutdown();
    assert_eq!(harness.driver.take(), vec![Op::Shutdown]);

    harness.handle.attach_window(888);
    harness.player.pause();
    flush_tasks().await;
    assert!(harness.driver.snapshot().is_empty());
}
