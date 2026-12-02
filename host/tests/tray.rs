mod common;

use std::sync::{Arc, Mutex};

use common::{eventually, slice, subscribe};
use sc_library::Library;
use sc_player::Player;
use scd_autostart::AutostartHandle;
use scd_tray::{
    CloseDecision, MenuChange, MenuItemId, RawTrayEvent, SLICE_KEY, TrayBackend, TrayConfig,
    TrayDriver, TrayIconImage, TrayRect,
};
use serde_json::{Value, json};
use tokio::sync::mpsc;

const TRACK_1: &str = "soundcloud:tracks:1";
const TRACK_2: &str = "soundcloud:tracks:2";

#[derive(Clone)]
struct RecordingDriver {
    available: bool,
    reason: Option<String>,
    changes: Arc<Mutex<Vec<Vec<MenuChange>>>>,
}

impl RecordingDriver {
    fn online() -> Self {
        Self {
            available: true,
            reason: None,
            changes: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn offline(reason: &str) -> Self {
        Self {
            available: false,
            reason: Some(reason.to_owned()),
            changes: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn take_changes(&self) -> Vec<Vec<MenuChange>> {
        std::mem::take(&mut self.changes.lock().unwrap())
    }
}

impl TrayDriver for RecordingDriver {
    fn backend(&self) -> TrayBackend {
        if self.available {
            TrayBackend::Native
        } else {
            TrayBackend::Unavailable
        }
    }

    fn available(&self) -> bool {
        self.available
    }

    fn reason(&self) -> Option<String> {
        self.reason.clone()
    }

    fn apply_menu(&self, changes: &[MenuChange]) {
        self.changes.lock().unwrap().push(changes.to_vec());
    }

    fn set_icon(&self, _icon: &TrayIconImage) {}

    fn set_tooltip(&self, _tooltip: &str) {}

    fn icon_rect(&self) -> Option<TrayRect> {
        Some(TrayRect {
            x: 1000.0,
            y: 10.0,
            width: 24,
            height: 24,
        })
    }
}

fn track(id: i64, urn: &str, duration: u32) -> Value {
    json!({
        "id": id,
        "urn": urn,
        "title": format!("track {id}"),
        "duration": duration,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" },
    })
}

fn has_change(batches: &[Vec<MenuChange>], target: &MenuChange) -> bool {
    batches.iter().flatten().any(|change| change == target)
}

fn touches_other_text(batches: &[Vec<MenuChange>], allowed: MenuItemId) -> bool {
    const ITEMS: [MenuItemId; 5] = [
        MenuItemId::PlayPause,
        MenuItemId::Prev,
        MenuItemId::Next,
        MenuItemId::Like,
        MenuItemId::Quit,
    ];
    batches.iter().flatten().any(
        |c| matches!(c, MenuChange::SetText { id, .. } if *id != allowed && ITEMS.contains(id)),
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn tray_drives_player_library_autostart_and_menu_diffs() {
    let driver = RecordingDriver::online();
    let (event_tx, event_rx) = mpsc::unbounded_channel();
    let driver_for_host = driver.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.tray = TrayConfig::custom(Box::new(driver_for_host), Some(event_rx));
        },
    )
    .await;

    let autostart = fixture.host.app().state::<AutostartHandle>().clone();
    assert!(autostart.slice().get().tray_available);
    assert_eq!(fixture.host.close_decision(), CloseDecision::HideToTray);

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[SLICE_KEY, scd_autostart::SLICE_KEY]).await;
    assert_eq!(slice(&snapshot, SLICE_KEY)["available"], true);
    assert_eq!(slice(&snapshot, SLICE_KEY)["backend"], "native");
    assert_eq!(slice(&snapshot, SLICE_KEY)["closeDecision"], "hideToTray");
    assert_eq!(
        slice(&snapshot, scd_autostart::SLICE_KEY)["trayAvailable"],
        true
    );

    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({
                "track": track(1, TRACK_1, 60_000),
                "queue": [track(1, TRACK_1, 60_000), track(2, TRACK_2, 60_000)],
            }),
        )
        .await;
    let player = fixture.host.app().state::<Player>().clone();
    let library = fixture.host.app().state::<Library>().clone();
    assert!(player.now().playing);

    eventually("menu updates for playing track", || {
        let driver = driver.clone();
        async move {
            has_change(
                &driver.changes.lock().unwrap(),
                &MenuChange::SetText {
                    id: MenuItemId::PlayPause,
                    text: "Pause".into(),
                },
            )
        }
    })
    .await;
    driver.take_changes();

    event_tx
        .send(RawTrayEvent::Menu(MenuItemId::PlayPause))
        .unwrap();
    eventually("tray playPause pauses player", || {
        let player = player.clone();
        async move { !player.now().playing }
    })
    .await;
    eventually(
        "playPause label and icon change to Play incrementally",
        || {
            let driver = driver.clone();
            async move {
                let changes = driver.changes.lock().unwrap();
                has_change(
                    &changes,
                    &MenuChange::SetText {
                        id: MenuItemId::PlayPause,
                        text: "Play".into(),
                    },
                ) && has_change(
                    &changes,
                    &MenuChange::SetIcon {
                        id: MenuItemId::PlayPause,
                        icon: Some("media-playback-start"),
                    },
                ) && !touches_other_text(&changes, MenuItemId::PlayPause)
            }
        },
    )
    .await;
    driver.take_changes();

    event_tx.send(RawTrayEvent::Menu(MenuItemId::Next)).unwrap();
    eventually("tray next advances to track 2", || {
        let player = player.clone();
        async move { player.now().track.as_deref() == Some(TRACK_2) }
    })
    .await;

    event_tx.send(RawTrayEvent::Menu(MenuItemId::Prev)).unwrap();
    eventually("tray prev returns to track 1", || {
        let player = player.clone();
        async move { player.now().track.as_deref() == Some(TRACK_1) }
    })
    .await;
    driver.take_changes();

    assert!(!library.reaction(TRACK_1).liked);
    event_tx.send(RawTrayEvent::Menu(MenuItemId::Like)).unwrap();
    eventually("tray like marks current track liked", || {
        let library = library.clone();
        async move { library.reaction(TRACK_1).liked }
    })
    .await;
    eventually("like checked state updates incrementally", || {
        let driver = driver.clone();
        async move {
            let changes = driver.changes.lock().unwrap();
            has_change(
                &changes,
                &MenuChange::SetChecked {
                    id: MenuItemId::Like,
                    checked: true,
                },
            ) && !touches_other_text(&changes, MenuItemId::Like)
        }
    })
    .await;
    driver.take_changes();

    fixture
        .rpc(&cookie, "settings.patch", json!({ "language": "ru" }))
        .await;
    eventually("language switch translates menu labels to Russian", || {
        let driver = driver.clone();
        async move {
            has_change(
                &driver.changes.lock().unwrap(),
                &MenuChange::SetText {
                    id: MenuItemId::Quit,
                    text: "Выход".into(),
                },
            )
        }
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "closeAction": "quit" }),
        )
        .await;
    eventually(
        "close action setting updates tray close decision",
        || async { fixture.host.close_decision() == CloseDecision::Quit },
    )
    .await;

    event_tx
        .send(RawTrayEvent::AvailabilityChanged {
            available: false,
            reason: Some("watcher gone".into()),
        })
        .unwrap();
    eventually("availability drop updates autostart", || {
        let autostart = autostart.clone();
        async move { !autostart.slice().get().tray_available }
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn failed_tray_disables_autostart_tray_and_forces_quit_on_close() {
    let driver = RecordingDriver::offline("tray init failed");
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.tray = TrayConfig::custom(Box::new(driver), None);
        },
    )
    .await;

    let autostart = fixture.host.app().state::<AutostartHandle>().clone();
    assert!(!autostart.slice().get().tray_available);
    assert_eq!(fixture.host.close_decision(), CloseDecision::Quit);
    let status = fixture.host.tray().status();
    assert!(!status.available);
    assert_eq!(status.reason.as_deref(), Some("tray init failed"));
}
