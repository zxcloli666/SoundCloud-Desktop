use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use scd_boot::RestartPlan;
use scd_instance::Acquire;
use scd_tray::{
    MINI_PLAYER_FILE, MenuChange, RawTrayEvent, TrayBackend, TrayConfig, TrayDriver, TrayIconImage,
    TrayRect, TrayShellEvent,
};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::mpsc;

use crate::{DEADLINE, common};

const RELAUNCH_OUT_ENV: &str = "SCD_HOST_SHELL_RELAUNCH_OUT";

#[derive(Clone)]
struct OnlineDriver {
    changes: Arc<Mutex<Vec<Vec<MenuChange>>>>,
}

impl OnlineDriver {
    fn new() -> Self {
        Self {
            changes: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl TrayDriver for OnlineDriver {
    fn backend(&self) -> TrayBackend {
        TrayBackend::Native
    }

    fn available(&self) -> bool {
        true
    }

    fn reason(&self) -> Option<String> {
        None
    }

    fn apply_menu(&self, changes: &[MenuChange]) {
        self.changes.lock().unwrap().push(changes.to_vec());
    }

    fn set_icon(&self, _icon: &TrayIconImage) {}

    fn set_tooltip(&self, _tooltip: &str) {}

    fn icon_rect(&self) -> Option<TrayRect> {
        None
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn prepare_restart_persists_state_releases_local_lock_and_relaunches() {
    let local_dir = tempfile::tempdir().unwrap();
    let local_path = local_dir.path().to_path_buf();
    let local_for_setup = local_path.clone();
    let out_dir = tempfile::tempdir().unwrap();
    let out_file = out_dir.path().join("child.txt");
    let out_for_setup = out_file.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.local_data_dir = local_for_setup;
            setup
                .boot
                .saved_env
                .insert_original(RELAUNCH_OUT_ENV, Some(out_for_setup.into_os_string()));
            assert!(setup.acquire_instance(&[]).unwrap());
        },
    )
    .await;

    assert!(local_path.join("instance.lock").exists());
    fixture.host.tray().record_popover_move(222, 333);

    let exe = std::env::current_exe().unwrap();
    let plan = RestartPlan {
        program: exe,
        args: vec![
            "--exact".to_owned(),
            "lifecycle::helper_host_relaunch_child".to_owned(),
            "--ignored".to_owned(),
        ],
    };

    let mut events = fixture.host.tray_events();
    fixture.host.prepare_restart(Some(plan)).await.unwrap();

    tokio::time::timeout(DEADLINE, async {
        loop {
            match events.recv().await {
                Ok(TrayShellEvent::Quit) => return,
                Err(RecvError::Closed) => panic!("tray events closed"),
                _ => {}
            }
        }
    })
    .await
    .expect("quit after prepare_restart");

    let saved_pos = fs::read_to_string(fixture.dir.path().join(MINI_PLAYER_FILE)).unwrap();
    assert_eq!(saved_pos, r#"{"x":222,"y":333}"#);

    assert!(matches!(
        scd_instance::acquire(&local_path, &[]).unwrap(),
        Acquire::Primary(_)
    ));

    wait_for_file(&out_file);
    assert_eq!(fs::read_to_string(&out_file).unwrap(), "1");
}

#[test]
#[ignore]
fn helper_host_relaunch_child() {
    let out = std::env::var(RELAUNCH_OUT_ENV).unwrap();
    let val = std::env::var(scd_autostart::USER_RESTART_ENV).unwrap_or_default();
    let tmp = format!("{out}.tmp");
    fs::write(&tmp, val).unwrap();
    fs::rename(&tmp, &out).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn tray_offline_reveals_window_started_hidden_and_exit_persists_popover() {
    let driver = OnlineDriver::new();
    let (event_tx, event_rx) = mpsc::unbounded_channel();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.tray = TrayConfig::custom(Box::new(driver), Some(event_rx))
                .with_data_dir(setup.data_dir.clone());
        },
    )
    .await;

    fixture.host.mark_started_hidden(true);
    let mut events = fixture.host.tray_events();
    event_tx
        .send(RawTrayEvent::AvailabilityChanged {
            available: false,
            reason: Some("watcher dropped".to_owned()),
        })
        .unwrap();

    tokio::time::timeout(DEADLINE, async {
        loop {
            match events.recv().await {
                Ok(TrayShellEvent::ShowWindow) => return,
                Err(RecvError::Closed) => panic!("tray events closed"),
                _ => {}
            }
        }
    })
    .await
    .expect("show window when tray drops offline");

    fixture.host.tray().record_popover_move(444, 555);
    fixture.host.shutdown_for_exit(false);
    let raw = fs::read_to_string(fixture.dir.path().join(MINI_PLAYER_FILE)).unwrap();
    assert_eq!(raw, r#"{"x":444,"y":555}"#);
}

fn wait_for_file(path: &Path) {
    let start = Instant::now();
    while !path.exists() {
        assert!(
            start.elapsed() < DEADLINE,
            "timed out waiting for {}",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}
