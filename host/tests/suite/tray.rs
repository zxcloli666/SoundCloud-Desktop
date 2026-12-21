use crate::common;

use std::sync::{Arc, Mutex};

use common::{eventually, slice, subscribe};
use sc_library::Library;
use sc_player::Player;
use scd_autostart::AutostartHandle;
use scd_tray::{
    CloseDecision, MenuChange, MenuItemId, MenuState, RawTrayEvent, SLICE_KEY, TrayBackend,
    TrayConfig, TrayDriver, TrayIconImage, TrayRect,
};
use serde_json::{Value, json};
use tokio::sync::mpsc;

const TRACK_1: &str = "soundcloud:tracks:1";
const TRACK_2: &str = "soundcloud:tracks:2";

#[derive(Clone, Default)]
struct RecordingDriver {
    reason: Option<String>,
    changes: Arc<Mutex<Vec<Vec<MenuChange>>>>,
    menu: Arc<Mutex<Option<MenuState>>>,
}

impl RecordingDriver {
    fn online() -> Self {
        Self::default()
    }

    fn offline(reason: &str) -> Self {
        Self {
            reason: Some(reason.to_owned()),
            ..Self::default()
        }
    }

    fn take_changes(&self) -> Vec<Vec<MenuChange>> {
        std::mem::take(&mut self.changes.lock().unwrap())
    }

    fn menu(&self) -> Option<MenuState> {
        self.menu.lock().unwrap().clone()
    }
}

impl TrayDriver for RecordingDriver {
    fn backend(&self) -> TrayBackend {
        if self.available() {
            TrayBackend::Native
        } else {
            TrayBackend::Unavailable
        }
    }

    fn available(&self) -> bool {
        self.reason.is_none()
    }

    fn reason(&self) -> Option<String> {
        self.reason.clone()
    }

    fn apply_menu(&self, changes: &[MenuChange]) {
        self.changes.lock().unwrap().push(changes.to_vec());
    }

    fn sync_menu_state(&self, state: &MenuState) {
        *self.menu.lock().unwrap() = Some(state.clone());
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
            setup.tray = TrayConfig::custom(Box::new(driver_for_host), Some(event_rx))
                .with_data_dir(setup.data_dir.clone());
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
    assert_eq!(
        slice(&snapshot, SLICE_KEY)["close_decision"],
        "hide_to_tray"
    );
    assert_eq!(
        slice(&snapshot, scd_autostart::SLICE_KEY)["tray_available"],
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

    eventually("menu updates for playing track", || async {
        has_change(
            &driver.changes.lock().unwrap(),
            &MenuChange::SetText {
                id: MenuItemId::PlayPause,
                text: "Pause".into(),
            },
        )
    })
    .await;
    driver.take_changes();

    event_tx
        .send(RawTrayEvent::Menu(MenuItemId::PlayPause))
        .unwrap();
    eventually("tray playPause pauses player", || async {
        !player.now().playing
    })
    .await;
    eventually(
        "playPause label and icon change to Play incrementally",
        || async {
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
                && driver.menu().is_some_and(|menu| !menu.playing)
        },
    )
    .await;
    driver.take_changes();

    event_tx.send(RawTrayEvent::Menu(MenuItemId::Next)).unwrap();
    eventually("tray next advances to track 2", || async {
        player.now().track.as_deref() == Some(TRACK_2)
    })
    .await;

    event_tx.send(RawTrayEvent::Menu(MenuItemId::Prev)).unwrap();
    eventually("tray prev returns to track 1", || async {
        player.now().track.as_deref() == Some(TRACK_1)
    })
    .await;
    eventually("menu syncs back to playing track 1", || async {
        driver.menu().is_some_and(|menu| {
            menu.playing && menu.now_playing.as_deref() == Some("track 1 - fixture")
        })
    })
    .await;
    driver.take_changes();

    assert!(!library.reaction(TRACK_1).liked);
    event_tx.send(RawTrayEvent::Menu(MenuItemId::Like)).unwrap();
    eventually("tray like marks current track liked", || async {
        library.reaction(TRACK_1).liked
    })
    .await;
    eventually("like checked state updates incrementally", || async {
        let changes = driver.changes.lock().unwrap();
        has_change(
            &changes,
            &MenuChange::SetChecked {
                id: MenuItemId::Like,
                checked: true,
            },
        ) && !touches_other_text(&changes, MenuItemId::Like)
    })
    .await;
    driver.take_changes();

    fixture
        .rpc(&cookie, "settings.patch", json!({ "language": "ru" }))
        .await;
    eventually(
        "language switch translates menu labels to Russian",
        || async {
            has_change(
                &driver.changes.lock().unwrap(),
                &MenuChange::SetText {
                    id: MenuItemId::Quit,
                    text: "Выход".into(),
                },
            )
        },
    )
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "close_action": "quit" }),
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
    eventually("availability drop updates autostart", || async {
        !autostart.slice().get().tray_available
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn failed_tray_disables_autostart_tray_and_forces_quit_on_close() {
    let driver = RecordingDriver::offline("tray init failed");
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.tray =
                TrayConfig::custom(Box::new(driver), None).with_data_dir(setup.data_dir.clone());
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
