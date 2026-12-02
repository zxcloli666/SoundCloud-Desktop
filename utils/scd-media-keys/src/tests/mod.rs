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
use crate::{HeadsetHook, HeadsetKey, Replay};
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
    app: App,
    player: Player,
    deck: sc_app::Slice<PlayerDeck>,
    handle: MediaKeysHandle,
    driver: RecordingDriver,
    events_tx: mpsc::UnboundedSender<MediaKeyEvent>,
    shell_events: Arc<Mutex<Vec<MediaShellEvent>>>,
    _dir: TempDir,
}

impl Drop for Harness {
    fn drop(&mut self) {
        self.handle.shutdown();
    }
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
        app,
        player,
        deck,
        handle,
        driver,
        events_tx,
        shell_events,
        _dir: dir,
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

mod headset;
mod keys;
mod metadata;
mod position;
