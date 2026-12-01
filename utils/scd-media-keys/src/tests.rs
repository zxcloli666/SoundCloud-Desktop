use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sc_api::Api;
use sc_api::testing::endpoints;
use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use sc_model::Track;
use sc_net::{Net, NetConfig};
use sc_player::{DECK_KEY, NOW_KEY, Player, PlayerDeck, Timing};
use sc_store::Store;
use serde_json::json;
use souvlaki::{MediaControlEvent, MediaPosition, SeekDirection};
use tempfile::TempDir;
use tokio::sync::mpsc;

use crate::platform::map_event;
use crate::{
    MediaKeyEvent, MediaKeysConfig, MediaKeysDriver, MediaKeysHandle, MediaShellEvent,
    PlaybackState, TrackMetadata, cover_url_of, metadata_of, register,
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Op {
    Metadata(TrackMetadata),
    Playback(PlaybackState),
    Clear,
    AttachWindow(isize),
    Shutdown,
}

#[derive(Clone)]
struct RecordingDriver {
    periodic: bool,
    ops: Arc<Mutex<Vec<Op>>>,
}

impl RecordingDriver {
    fn new(periodic: bool) -> Self {
        Self {
            periodic,
            ops: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn take(&self) -> Vec<Op> {
        std::mem::take(&mut self.ops.lock().unwrap())
    }

    fn snapshot(&self) -> Vec<Op> {
        self.ops.lock().unwrap().clone()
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

    fn periodic_position_sync(&self) -> bool {
        self.periodic
    }

    fn shutdown(&self) {
        self.ops.lock().unwrap().push(Op::Shutdown);
    }
}

struct NoWindow;

impl Window for NoWindow {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn close(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
        Ok(())
    }

    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

struct NoOpener;

impl Opener for NoOpener {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }

    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

struct Harness {
    _dir: TempDir,
    app: App,
    player: Player,
    deck: sc_app::Slice<PlayerDeck>,
    handle: MediaKeysHandle,
    driver: RecordingDriver,
    events_tx: mpsc::UnboundedSender<MediaKeyEvent>,
    shell_events: Arc<Mutex<Vec<MediaShellEvent>>>,
}

fn boot(periodic: bool) -> Harness {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        version: "0.0.0-test".to_owned(),
        data_dir: dir.path().to_path_buf(),
        cache_dir: dir.path().join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoWindow),
        opener: Arc::new(NoOpener),
        picker: Arc::new(NoPicker),
    };
    let mut builder = App::builder(config, tokio::runtime::Handle::current(), ports);
    let store = Store::new(dir.path().join("state"), tokio::runtime::Handle::current());
    let net = Net::new(NetConfig::new(dir.path(), dir.path().join("cache"))).unwrap();
    let api = Api::new(
        net,
        endpoints(
            "http://127.0.0.1:1",
            "http://127.0.0.1:1",
            "http://127.0.0.1:1",
        ),
    );
    let player = sc_player::register(&mut builder, &store, &api, Timing::default()).unwrap();
    let deck = builder.slice(DECK_KEY, PlayerDeck::default());
    let driver = RecordingDriver::new(periodic);
    let (events_tx, events_rx) = mpsc::unbounded_channel();
    let shell_events = Arc::new(Mutex::new(Vec::new()));
    let shell_sink = Arc::clone(&shell_events);
    let media_config = MediaKeysConfig::custom(Box::new(driver.clone()), Some(events_rx))
        .on_shell(move |event| shell_sink.lock().unwrap().push(event));
    let handle = register(&mut builder, media_config, player.clone());
    let app = builder.build();
    Harness {
        _dir: dir,
        app,
        player,
        deck,
        handle,
        driver,
        events_tx,
        shell_events,
    }
}

fn sample_track(
    id: i64,
    title: &str,
    username: &str,
    artwork: Option<&str>,
    avatar: Option<&str>,
    album: Option<&str>,
    duration: u32,
) -> Track {
    let enrichment = album.map(|album_title| {
        json!({
            "state": "done",
            "upload_kind": "track",
            "album": { "id": "alb-1", "title": album_title, "type": "album" }
        })
    });
    serde_json::from_value(json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": duration,
        "artwork_url": artwork,
        "user": {
            "id": 7,
            "urn": "soundcloud:users:7",
            "username": username,
            "avatar_url": avatar,
        },
        "enrichment": enrichment,
    }))
    .unwrap()
}

async fn flush_tasks() {
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
}

#[test]
fn metadata_extracts_display_fields_album_cover_and_duration() {
    let track = sample_track(
        1,
        "Night Drive",
        "Wave Artist",
        Some("https://i1.sndcdn.com/artworks-abc-large.jpg"),
        Some("https://i1.sndcdn.com/avatars-xyz-large.jpg"),
        Some("Midnight EP"),
        185_000,
    );
    let meta = metadata_of(&track, None);
    assert_eq!(meta.title, "Night Drive");
    assert_eq!(meta.artist, "Wave Artist");
    assert_eq!(meta.album.as_deref(), Some("Midnight EP"));
    assert_eq!(
        meta.cover_url.as_deref(),
        Some("https://i1.sndcdn.com/artworks-abc-t500x500.jpg")
    );
    assert_eq!(meta.duration, Some(Duration::from_secs(185)));

    let decoded = metadata_of(&track, Some(186.5));
    assert_eq!(decoded.duration, Some(Duration::from_millis(186_500)));

    let fallback = sample_track(
        2,
        "No Art",
        "Uploader",
        Some("local://cover/2"),
        Some("https://i1.sndcdn.com/avatars-xyz-large.jpg"),
        None,
        0,
    );
    assert_eq!(
        cover_url_of(&fallback).as_deref(),
        Some("https://i1.sndcdn.com/avatars-xyz-t500x500.jpg")
    );
    assert_eq!(metadata_of(&fallback, None).album, None);
    assert_eq!(metadata_of(&fallback, None).duration, None);
}

#[test]
fn souvlaki_event_mapping_handles_keys_and_relative_seeks() {
    assert_eq!(
        map_event(MediaControlEvent::Play),
        Some(MediaKeyEvent::Play)
    );
    assert_eq!(
        map_event(MediaControlEvent::Pause),
        Some(MediaKeyEvent::Pause)
    );
    assert_eq!(
        map_event(MediaControlEvent::Toggle),
        Some(MediaKeyEvent::Toggle)
    );
    assert_eq!(
        map_event(MediaControlEvent::Stop),
        Some(MediaKeyEvent::Stop)
    );
    assert_eq!(
        map_event(MediaControlEvent::Next),
        Some(MediaKeyEvent::Next)
    );
    assert_eq!(
        map_event(MediaControlEvent::Previous),
        Some(MediaKeyEvent::Previous)
    );
    assert_eq!(
        map_event(MediaControlEvent::SetPosition(MediaPosition(
            Duration::from_secs(42)
        ))),
        Some(MediaKeyEvent::Seek(Duration::from_secs(42)))
    );
    assert_eq!(
        map_event(MediaControlEvent::Seek(SeekDirection::Forward)),
        Some(MediaKeyEvent::SeekRelative(10.0))
    );
    assert_eq!(
        map_event(MediaControlEvent::Seek(SeekDirection::Backward)),
        Some(MediaKeyEvent::SeekRelative(-10.0))
    );
    assert_eq!(
        map_event(MediaControlEvent::SeekBy(
            SeekDirection::Forward,
            Duration::from_secs(5)
        )),
        Some(MediaKeyEvent::SeekRelative(5.0))
    );
    assert_eq!(
        map_event(MediaControlEvent::SeekBy(
            SeekDirection::Backward,
            Duration::from_secs(15)
        )),
        Some(MediaKeyEvent::SeekRelative(-15.0))
    );
    assert_eq!(
        map_event(MediaControlEvent::Raise),
        Some(MediaKeyEvent::Raise)
    );
    assert_eq!(
        map_event(MediaControlEvent::Quit),
        Some(MediaKeyEvent::Quit)
    );
    assert_eq!(map_event(MediaControlEvent::SetVolume(0.5)), None);
    assert_eq!(
        map_event(MediaControlEvent::OpenUri("https://example.com".into())),
        None
    );
}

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
