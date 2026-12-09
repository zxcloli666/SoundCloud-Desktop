#![cfg(target_os = "linux")]

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use sc_api::Api;
use sc_api::testing::endpoints;
use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use sc_model::Track;
use sc_net::{Net, NetConfig};
use sc_player::{DECK_KEY, Player, PlayerDeck, Timing};
use sc_store::Store;
use scd_media_keys::{DISPLAY_NAME, MPRIS_BUS_SUFFIX, MediaKeysConfig, MediaKeysHandle, register};
use serde_json::json;
use zbus::fdo::DBusProxy;
use zbus::names::BusName;
use zbus::zvariant::OwnedValue;
use zbus::{Connection, Proxy};

const MPRIS_PATH: &str = "/org/mpris/MediaPlayer2";
const MPRIS_ROOT: &str = "org.mpris.MediaPlayer2";
const MPRIS_PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const DEADLINE: Duration = Duration::from_secs(10);

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "real OS session, CI step Real OS session"]
async fn linux_mpris_claims_bus_name_publishes_metadata_and_handles_dbus_controls() {
    let _bus = PrivateBus::start();
    let (_dir, _app, player, handle) = boot_system();
    let _cleanup = MediaCleanup(handle.clone());

    let bus_name = format!("org.mpris.MediaPlayer2.{MPRIS_BUS_SUFFIX}");
    let conn = Connection::session().await.unwrap();
    let dbus = DBusProxy::new(&conn).await.unwrap();
    let owned_name = BusName::try_from(bus_name.as_str()).unwrap();

    let start = Instant::now();
    while !dbus.name_has_owner(owned_name.clone()).await.unwrap() {
        assert!(start.elapsed() < DEADLINE, "MPRIS bus name not acquired");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let root = Proxy::new(&conn, bus_name.as_str(), MPRIS_PATH, MPRIS_ROOT)
        .await
        .unwrap();
    assert_eq!(
        root.get_property::<String>("Identity").await.unwrap(),
        DISPLAY_NAME
    );

    let mpris = Proxy::new(&conn, bus_name.as_str(), MPRIS_PATH, MPRIS_PLAYER)
        .await
        .unwrap();

    let t1 = sample_track(1, "Pulse Wave", "Analog Lab", "Signal LP", 190_000);
    let t2 = sample_track(2, "Second Echo", "Analog Lab", "Signal LP", 210_000);
    player.play(t1.clone(), Some(vec![t1, t2]), None);

    wait_property(&mpris, "PlaybackStatus", |status: &String| {
        status == "Playing"
    })
    .await;
    let meta = wait_metadata(&mpris, "Pulse Wave").await;
    let artists =
        Vec::<String>::try_from(meta.get("xesam:artist").unwrap().try_clone().unwrap()).unwrap();
    assert_eq!(artists, vec!["Analog Lab".to_owned()]);
    assert_eq!(
        String::try_from(meta.get("xesam:album").unwrap().try_clone().unwrap()).unwrap(),
        "Signal LP"
    );

    let _: () = mpris.call("Pause", &()).await.unwrap();
    wait_property(&mpris, "PlaybackStatus", |status: &String| {
        status == "Paused"
    })
    .await;
    assert!(!player.now().playing);

    let _: () = mpris.call("Next", &()).await.unwrap();
    wait_metadata(&mpris, "Second Echo").await;
    assert_eq!(player.now().track.as_deref(), Some("soundcloud:tracks:2"));

    handle.shutdown();
    let start = Instant::now();
    while dbus.name_has_owner(owned_name.clone()).await.unwrap() {
        assert!(start.elapsed() < DEADLINE, "MPRIS bus name not released");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

async fn wait_property<T>(proxy: &Proxy<'_>, name: &str, check: impl Fn(&T) -> bool) -> T
where
    T: TryFrom<OwnedValue>,
    T::Error: Into<zbus::Error>,
{
    let start = Instant::now();
    while start.elapsed() < DEADLINE {
        if let Ok(value) = proxy.get_property::<T>(name).await
            && check(&value)
        {
            return value;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("timed out waiting for MPRIS property {name}");
}

async fn wait_metadata(proxy: &Proxy<'_>, expected_title: &str) -> HashMap<String, OwnedValue> {
    let start = Instant::now();
    while start.elapsed() < DEADLINE {
        if let Ok(meta) = proxy
            .get_property::<HashMap<String, OwnedValue>>("Metadata")
            .await
            && meta
                .get("xesam:title")
                .and_then(|v| v.try_clone().ok())
                .and_then(|v| String::try_from(v).ok())
                .as_deref()
                == Some(expected_title)
        {
            return meta;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("timed out waiting for MPRIS title {expected_title}");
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

struct MediaCleanup(MediaKeysHandle);

impl Drop for MediaCleanup {
    fn drop(&mut self) {
        self.0.shutdown();
    }
}

struct PrivateBus {
    child: Child,
}

impl PrivateBus {
    fn start() -> Self {
        let mut child = Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--nopidfile", "--print-address=1"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("dbus-daemon must start");
        let stdout = child.stdout.take().unwrap();
        let mut address = String::new();
        BufReader::new(stdout).read_line(&mut address).unwrap();
        let address = address.trim().to_owned();
        assert!(!address.is_empty(), "dbus-daemon printed empty address");
        unsafe {
            std::env::set_var("DBUS_SESSION_BUS_ADDRESS", &address);
        }
        Self { child }
    }
}

impl Drop for PrivateBus {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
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
