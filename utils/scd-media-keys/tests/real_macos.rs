#[cfg(target_os = "macos")]
fn main() {
    if std::env::args().any(|arg| arg == "--ignored" || arg == "--include-ignored") {
        macos::macos_now_playing_publishes_metadata_playback_state_and_clears_on_shutdown();
        println!(
            "test macos_now_playing_publishes_metadata_playback_state_and_clears_on_shutdown ... ok"
        );
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
mod macos {
    use std::path::Path;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2::{MainThreadMarker, msg_send};
    use objc2_foundation::{NSDictionary, NSString};
    use sc_api::Api;
    use sc_api::testing::endpoints;
    use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
    use sc_model::Track;
    use sc_net::{Net, NetConfig};
    use sc_player::{DECK_KEY, Player, PlayerDeck, Timing};
    use sc_store::Store;
    use scd_media_keys::{MediaKeysConfig, MediaKeysHandle, register};
    use serde_json::json;

    const DEADLINE: Duration = Duration::from_secs(10);
    const PLAYING: usize = 1;
    const PAUSED: usize = 2;
    const STOPPED: usize = 3;

    #[link(name = "MediaPlayer", kind = "framework")]
    unsafe extern "C" {
        static MPMediaItemPropertyTitle: &'static NSString;
        static MPMediaItemPropertyArtist: &'static NSString;
        static MPMediaItemPropertyAlbumTitle: &'static NSString;
    }

    pub fn macos_now_playing_publishes_metadata_playback_state_and_clears_on_shutdown() {
        let _mtm = MainThreadMarker::new().expect("the real macOS session runs on the main thread");
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        rt.block_on(async move {
            let (_dir, _app, player, handle) = boot_system();
            let _cleanup = MediaCleanup(handle.clone());

            let track = sample_track(202, "Harbor Echo", "Coastal Synth", "Bay EP", 180_000);
            player.play(track, None, None);

            wait_until("MPNowPlayingInfoCenter updated for playing track", || {
                now_playing_state() == PLAYING
                    && now_playing_string(unsafe { MPMediaItemPropertyTitle }).as_deref()
                        == Some("Harbor Echo")
                    && now_playing_string(unsafe { MPMediaItemPropertyArtist }).as_deref()
                        == Some("Coastal Synth")
                    && now_playing_string(unsafe { MPMediaItemPropertyAlbumTitle }).as_deref()
                        == Some("Bay EP")
            })
            .await;

            player.pause();
            wait_until("MPNowPlayingInfoCenter reflects paused state", || {
                now_playing_state() == PAUSED
            })
            .await;

            handle.shutdown();
            assert_eq!(now_playing_state(), STOPPED);
            assert!(now_playing_string(unsafe { MPMediaItemPropertyTitle }).is_none());
        });
    }

    fn default_center() -> Retained<AnyObject> {
        let cls = AnyClass::get(c"MPNowPlayingInfoCenter").expect("MPNowPlayingInfoCenter class");
        unsafe { msg_send![cls, defaultCenter] }
    }

    fn now_playing_state() -> usize {
        let center = default_center();
        unsafe { msg_send![&*center, playbackState] }
    }

    fn now_playing_string(key: &NSString) -> Option<String> {
        let center = default_center();
        let info: Option<Retained<NSDictionary<NSString, AnyObject>>> =
            unsafe { msg_send![&*center, nowPlayingInfo] };
        let info = info?;
        let val = info.objectForKey(key)?;
        let text: Option<Retained<NSString>> = val.downcast::<NSString>().ok();
        text.map(|s| s.to_string())
    }

    async fn wait_until(what: &str, mut check: impl FnMut() -> bool) {
        let start = Instant::now();
        while start.elapsed() < DEADLINE {
            if check() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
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
        let mut media_cfg = MediaKeysConfig::system();
        media_cfg.on_main_thread(|job| job());
        let handle = register(&mut builder, media_cfg, player.clone());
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
}
