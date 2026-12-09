#![cfg(target_os = "windows")]

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use sc_api::Api;
use sc_api::testing::endpoints;
use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use sc_model::Track;
use sc_net::{Net, NetConfig};
use sc_player::{DECK_KEY, Player, PlayerDeck, Timing};
use sc_store::Store;
use scd_media_keys::{MediaKeysConfig, MediaKeysHandle, register};
use serde_json::json;
use windows::Media::{MediaPlaybackStatus, SystemMediaTransportControls};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::WinRT::ISystemMediaTransportControlsInterop;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_OVERLAPPEDWINDOW,
};
use windows::core::w;

const DEADLINE: Duration = Duration::from_secs(10);

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "real OS session, CI step Real OS session"]
async fn windows_smtc_publishes_metadata_playback_status_and_detaches_on_shutdown() {
    let window = TestWindow::create();
    let (_dir, _app, player, handle) = boot_system();
    let _cleanup = MediaCleanup(handle.clone());

    handle.attach_window(window.hwnd.0 as isize);

    let track = sample_track(
        101,
        "Midnight Signal",
        "Synth Artist",
        "Night Album",
        215_000,
    );
    player.play(track, None, None);

    let interop: ISystemMediaTransportControlsInterop = windows::core::factory::<
        SystemMediaTransportControls,
        ISystemMediaTransportControlsInterop,
    >()
    .expect("SMTC interop factory");
    let controls: SystemMediaTransportControls =
        unsafe { interop.GetForWindow(window.hwnd) }.expect("SMTC for window");

    wait_until("SMTC playing and metadata published", || {
        let Ok(enabled) = controls.IsEnabled() else {
            return false;
        };
        let Ok(status) = controls.PlaybackStatus() else {
            return false;
        };
        let Ok(updater) = controls.DisplayUpdater() else {
            return false;
        };
        let Ok(props) = updater.MusicProperties() else {
            return false;
        };
        enabled
            && status == MediaPlaybackStatus::Playing
            && props.Title().is_ok_and(|t| t == "Midnight Signal")
            && props.Artist().is_ok_and(|a| a == "Synth Artist")
            && props.AlbumTitle().is_ok_and(|a| a == "Night Album")
    })
    .await;

    player.pause();
    wait_until("SMTC paused", || {
        controls
            .PlaybackStatus()
            .is_ok_and(|s| s == MediaPlaybackStatus::Paused)
    })
    .await;

    handle.shutdown();
    wait_until("SMTC disabled and stopped after shutdown", || {
        controls.IsEnabled().is_ok_and(|enabled| !enabled)
            && controls
                .PlaybackStatus()
                .is_ok_and(|s| s == MediaPlaybackStatus::Stopped)
    })
    .await;
}

async fn wait_until(what: &str, mut check: impl FnMut() -> bool) {
    let start = Instant::now();
    while start.elapsed() < DEADLINE {
        if check() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("timed out waiting for: {what}");
}

fn boot_system() -> (tempfile::TempDir, App, Player, MediaKeysHandle) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        version: "0.1.0".into(),
        data_dir: dir.path().to_path_buf(),
        cache_dir: dir.path().join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
        picker: Arc::new(NoPicker),
    };
    let runtime = tokio::runtime::Handle::current();
    let mut builder = App::builder(config, runtime.clone(), ports);
    let store = Store::new(dir.path().join("state"), runtime);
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
    let _deck = builder.slice(DECK_KEY, PlayerDeck::default());
    let handle = register(&mut builder, MediaKeysConfig::system(), player.clone());
    (dir, builder.build(), player, handle)
}

fn sample_track(id: i64, title: &str, artist: &str, album: &str, duration: u32) -> Track {
    serde_json::from_value(json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": duration,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": artist },
        "enrichment": {
            "state": "done",
            "upload_kind": "track",
            "album": { "id": "alb-1", "title": album, "type": "album" }
        }
    }))
    .unwrap()
}

struct TestWindow {
    hwnd: HWND,
}

impl TestWindow {
    fn create() -> Self {
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("scd-smtc-test"),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                100,
                100,
                None,
                None,
                None,
                None,
            )
            .expect("CreateWindowExW must succeed")
        };
        Self { hwnd }
    }
}

impl Drop for TestWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

struct MediaCleanup(MediaKeysHandle);

impl Drop for MediaCleanup {
    fn drop(&mut self) {
        self.0.shutdown();
    }
}

struct NoopWindow;

impl Window for NoopWindow {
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

struct NoopOpener;

impl Opener for NoopOpener {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }
    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
    }
}
