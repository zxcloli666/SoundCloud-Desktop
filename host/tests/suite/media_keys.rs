use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{eventually, slice, subscribe, wait_slice};
use sc_audio::Engine;
use sc_player::Player;
use scd_media_keys::{
    MediaKeyEvent, MediaKeysConfig, MediaKeysDriver, PlaybackState, TrackMetadata,
};
use scd_tray::TrayShellEvent;
use serde_json::{Value, json};
use tokio::sync::mpsc;

const TRACK_1: &str = "soundcloud:tracks:1";
const TRACK_2: &str = "soundcloud:tracks:2";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Op {
    Metadata(TrackMetadata),
    Playback(PlaybackState),
    Clear,
    AttachWindow(isize),
    Shutdown,
}

#[derive(Clone, Default)]
struct RecordingDriver {
    ops: Arc<Mutex<Vec<Op>>>,
}

impl RecordingDriver {
    fn snapshot(&self) -> Vec<Op> {
        self.ops.lock().unwrap().clone()
    }

    fn take(&self) -> Vec<Op> {
        std::mem::take(&mut self.ops.lock().unwrap())
    }
}

impl MediaKeysDriver for RecordingDriver {
    fn set_metadata(&self, metadata: &TrackMetadata) {
        self.ops
            .lock()
            .unwrap()
            .push(Op::Metadata(metadata.clone()));
    }

    fn set_playback(&self, playback: PlaybackState) {
        self.ops.lock().unwrap().push(Op::Playback(playback));
    }

    fn clear(&self) {
        self.ops.lock().unwrap().push(Op::Clear);
    }

    fn attach_window(&self, hwnd: isize) {
        self.ops.lock().unwrap().push(Op::AttachWindow(hwnd));
    }

    fn shutdown(&self) {
        self.ops.lock().unwrap().push(Op::Shutdown);
    }
}

fn track(id: i64, urn: &str, duration: u32, album: Option<&str>) -> Value {
    let enrichment = album.map(|title| {
        json!({
            "state": "done",
            "upload_kind": "track",
            "album": { "id": "alb-1", "title": title, "type": "album" }
        })
    });
    json!({
        "id": id,
        "urn": urn,
        "title": format!("track {id}"),
        "duration": duration,
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" },
        "enrichment": enrichment,
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn host_boots_media_keys_drives_player_and_shuts_down_on_drop() {
    let driver = RecordingDriver::default();
    let (event_tx, event_rx) = mpsc::unbounded_channel();
    let driver_for_host = driver.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.media_keys = MediaKeysConfig::custom(Box::new(driver_for_host), Some(event_rx));
        },
    )
    .await;

    fixture.host.attach_media_keys(1234);
    assert_eq!(driver.take(), vec![Op::AttachWindow(1234)]);

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &["player.now"]).await;
    assert_eq!(slice(&snapshot, "player.now")["track"], Value::Null);

    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({
                "track": track(1, TRACK_1, 60_000, Some("Fixture Album")),
                "queue": [
                    track(1, TRACK_1, 60_000, Some("Fixture Album")),
                    track(2, TRACK_2, 90_000, None),
                ],
            }),
        )
        .await;

    let expected_meta = TrackMetadata {
        title: "track 1".into(),
        artist: "fixture".into(),
        album: Some("Fixture Album".into()),
        cover_url: (!cfg!(target_os = "windows"))
            .then(|| "https://i1.sndcdn.com/artworks-1-t500x500.jpg".into()),
        duration: Some(Duration::from_secs(60)),
    };
    eventually("driver receives track 1 metadata", || {
        let driver = driver.clone();
        let expected = expected_meta.clone();
        async move {
            driver
                .snapshot()
                .iter()
                .any(|op| *op == Op::Metadata(expected.clone()))
        }
    })
    .await;

    let player = fixture.host.app().state::<Player>().clone();
    let engine = fixture.host.app().state::<Engine>().clone();
    wait_slice(
        &fixture,
        "track 1 finishes loading",
        "player.deck",
        |deck| deck["file"] == TRACK_1 && deck["loading"] == false,
    )
    .await;
    driver.take();

    event_tx.send(MediaKeyEvent::Pause).unwrap();
    eventually("pause key pauses player", || {
        let player = player.clone();
        let engine = engine.clone();
        async move { !player.now().playing && !engine.is_playing() }
    })
    .await;

    event_tx
        .send(MediaKeyEvent::Seek(Duration::from_millis(800)))
        .unwrap();
    eventually("absolute seek moves player position", || {
        let player = player.clone();
        let engine = engine.clone();
        async move {
            (player.position() - 0.8).abs() < 0.1 && (engine.position() - 0.8).abs() < 0.1
        }
    })
    .await;

    event_tx.send(MediaKeyEvent::SeekRelative(0.5)).unwrap();
    eventually("relative seek forward advances position", || {
        let player = player.clone();
        let engine = engine.clone();
        async move {
            (player.position() - 1.3).abs() < 0.1 && (engine.position() - 1.3).abs() < 0.1
        }
    })
    .await;

    event_tx.send(MediaKeyEvent::SeekRelative(-0.5)).unwrap();
    eventually("relative seek backward rewinds position", || {
        let player = player.clone();
        let engine = engine.clone();
        async move {
            (player.position() - 0.8).abs() < 0.1 && (engine.position() - 0.8).abs() < 0.1
        }
    })
    .await;

    event_tx.send(MediaKeyEvent::Play).unwrap();
    eventually("play key resumes player", || {
        let player = player.clone();
        async move { player.now().playing }
    })
    .await;

    event_tx.send(MediaKeyEvent::Next).unwrap();
    eventually("next key advances to track 2", || {
        let player = player.clone();
        async move { player.now().track.as_deref() == Some(TRACK_2) }
    })
    .await;

    event_tx.send(MediaKeyEvent::Previous).unwrap();
    eventually("previous key returns to track 1", || {
        let player = player.clone();
        async move { player.now().track.as_deref() == Some(TRACK_1) }
    })
    .await;

    let mut tray_events = fixture.host.tray_events();
    event_tx.send(MediaKeyEvent::Raise).unwrap();
    let raised = tokio::time::timeout(Duration::from_secs(5), tray_events.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(raised, TrayShellEvent::ShowWindow);

    driver.take();
    drop(engine);
    drop(player);
    drop(fixture);
    assert!(driver.snapshot().contains(&Op::Shutdown));
}
