#![cfg(target_os = "linux")]

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use sc_i18n::Lang;
use scd_tray::{
    CloseDecision, MenuState, TrayAction, TrayBackend, TrayConfig, TrayHandle, TrayShellEvent,
};
use tokio::sync::Notify;
use zbus::proxy::{Builder as ProxyBuilder, CacheProperties};
use zbus::{Connection, Proxy, interface};

const WATCHER_NAME: &str = "org.kde.StatusNotifierWatcher";
const WATCHER_PATH: &str = "/StatusNotifierWatcher";
const SNI_PATH: &str = "/StatusNotifierItem";
const SNI_IFACE: &str = "org.kde.StatusNotifierItem";
const DEADLINE: Duration = Duration::from_secs(10);

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "real OS session, CI step Real OS session"]
async fn linux_ksni_tray_registers_with_watcher_exposes_sni_and_tracks_watcher_loss() {
    let _bus = PrivateBus::start();
    let registered = Arc::new(Mutex::new(Vec::<(String, String)>::new()));
    let notified = Arc::new(Notify::new());

    let watcher = start_watcher(Arc::clone(&registered), Arc::clone(&notified)).await;
    let actions = Arc::new(Mutex::new(Vec::<TrayAction>::new()));
    let (_dir, _app, handle) = boot_system_tray(Arc::clone(&actions));
    let _cleanup = TrayCleanup(handle.clone());
    let mut shell = handle.shell_events();

    let status = handle.status();
    assert_eq!(status.backend, TrayBackend::Ksni);
    assert!(status.available, "watcher is online: {status:?}");
    assert_eq!(handle.close_decision(), CloseDecision::HideToTray);

    wait_until("StatusNotifierItem registered", || {
        !registered.lock().unwrap().is_empty()
    })
    .await;
    let (sender, item_service) = registered.lock().unwrap()[0].clone();
    let dest = if item_service.starts_with('/') {
        sender
    } else {
        item_service
    };

    let client = Connection::session().await.unwrap();
    let sni: Proxy<'_> = ProxyBuilder::new(&client)
        .destination(dest.as_str())
        .unwrap()
        .path(SNI_PATH)
        .unwrap()
        .interface(SNI_IFACE)
        .unwrap()
        .cache_properties(CacheProperties::No)
        .build()
        .await
        .unwrap();
    assert_eq!(
        sni.get_property::<String>("Id").await.unwrap(),
        "com.soundcloud.desktop"
    );
    assert_eq!(
        sni.get_property::<String>("Title").await.unwrap(),
        "SoundCloud Desktop"
    );
    assert_eq!(
        sni.get_property::<String>("Status").await.unwrap(),
        "Active"
    );

    let base_pixmap: Vec<(i32, i32, Vec<u8>)> = sni.get_property("IconPixmap").await.unwrap();
    assert_eq!(base_pixmap.len(), 1);
    assert_eq!(base_pixmap[0].0, 64);
    assert_eq!(base_pixmap[0].1, 64);

    handle.set_unread(true);
    let dotted_pixmap = wait_pixmap_changed(&sni, &base_pixmap).await;
    assert_ne!(dotted_pixmap[0].2, base_pixmap[0].2);

    handle.sync_menu(MenuState {
        lang: Lang::En,
        has_track: true,
        playing: true,
        ..MenuState::default()
    });

    let _: () = sni.call("Activate", &(120i32, 40i32)).await.unwrap();
    let event = tokio::time::timeout(DEADLINE, shell.recv())
        .await
        .unwrap()
        .unwrap();
    assert!(matches!(event, TrayShellEvent::ToggleMiniPlayer { .. }));
    wait_until("ToggleMiniPlayer action callback", || {
        actions
            .lock()
            .unwrap()
            .contains(&TrayAction::ToggleMiniPlayer)
    })
    .await;

    drop(watcher);
    wait_until(
        "watcher loss sets unavailable and Quit close decision",
        || !handle.status().available && handle.close_decision() == CloseDecision::Quit,
    )
    .await;

    let _restarted = start_watcher(Arc::clone(&registered), Arc::clone(&notified)).await;
    wait_until("watcher return restores availability", || {
        handle.status().available
    })
    .await;

    handle.shutdown();
}

async fn start_watcher(
    registered: Arc<Mutex<Vec<(String, String)>>>,
    notified: Arc<Notify>,
) -> Connection {
    zbus::connection::Builder::session()
        .unwrap()
        .name(WATCHER_NAME)
        .unwrap()
        .serve_at(
            WATCHER_PATH,
            FakeStatusNotifierWatcher {
                registered,
                notified,
            },
        )
        .unwrap()
        .build()
        .await
        .unwrap()
}

struct FakeStatusNotifierWatcher {
    registered: Arc<Mutex<Vec<(String, String)>>>,
    notified: Arc<Notify>,
}

#[interface(name = "org.kde.StatusNotifierWatcher")]
impl FakeStatusNotifierWatcher {
    fn register_status_notifier_item(
        &self,
        #[zbus(header)] header: zbus::message::Header<'_>,
        service: String,
    ) {
        let sender = header
            .sender()
            .map(|name| name.to_string())
            .unwrap_or_default();
        self.registered.lock().unwrap().push((sender, service));
        self.notified.notify_waiters();
    }

    #[zbus(property)]
    fn is_status_notifier_host_registered(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn protocol_version(&self) -> i32 {
        0
    }
}

async fn wait_pixmap_changed(
    sni: &Proxy<'_>,
    base: &[(i32, i32, Vec<u8>)],
) -> Vec<(i32, i32, Vec<u8>)> {
    let start = Instant::now();
    while start.elapsed() < DEADLINE {
        if let Ok(next) = sni
            .get_property::<Vec<(i32, i32, Vec<u8>)>>("IconPixmap")
            .await
            && next != base
        {
            return next;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("IconPixmap did not update with unread dot");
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

fn boot_system_tray(actions: Arc<Mutex<Vec<TrayAction>>>) -> (tempfile::TempDir, App, TrayHandle) {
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
    let mut builder = App::builder(config, tokio::runtime::Handle::current(), ports);
    let handle = scd_tray::register(&mut builder, TrayConfig::system(), move |action| {
        actions.lock().unwrap().push(action);
    });
    (dir, builder.build(), handle)
}

struct TrayCleanup(TrayHandle);

impl Drop for TrayCleanup {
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
