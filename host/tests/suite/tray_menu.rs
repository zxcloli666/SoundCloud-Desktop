use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{eventually, next, next_slice, slice, subscribe};
use reqwest::StatusCode;
use sc_auth::Auth;
use sc_player::Player;
use sc_settings::{SettingsHandle, StreamQuality};
use scd_host::{MINIPLAYER_SLICE_KEY, MiniPlayerCommand, OPEN_PLAYLIST_PICKER_EVENT, UI_ROUTE_KEY};
use scd_tray::{
    MenuChange, MenuItemId, MenuQuality, NativeMenuAction, NativeMenuModel, RawTrayEvent,
    SLICE_KEY, TrayBackend, TrayConfig, TrayDriver, TrayIconImage, TrayRect, TrayShellEvent,
    now_epoch_ms,
};
use serde_json::{Value, json};
use tokio::sync::{broadcast, mpsc};

const DEADLINE: Duration = Duration::from_secs(30);

#[derive(Clone, Default)]
struct RecordingDriver {
    tooltips: Arc<Mutex<Vec<String>>>,
}

impl TrayDriver for RecordingDriver {
    fn backend(&self) -> TrayBackend {
        TrayBackend::Native
    }
    fn available(&self) -> bool {
        true
    }
    fn apply_menu(&self, _: &[MenuChange]) {}
    fn set_icon(&self, _: &TrayIconImage) {}
    fn set_tooltip(&self, tooltip: &str) {
        self.tooltips.lock().unwrap().push(tooltip.to_owned());
    }
    fn icon_rect(&self) -> Option<TrayRect> {
        Some(TrayRect {
            x: 1100.0,
            y: 10.0,
            width: 24,
            height: 24,
        })
    }
}

pub(super) async fn next_ws_event(socket: &mut common::Socket, expected: &str) -> Value {
    tokio::time::timeout(DEADLINE, async {
        loop {
            let msg = next(socket).await;
            if msg["type"] == "event" && msg["name"] == expected {
                return msg["payload"].clone();
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("event {expected} never arrived"))
}

async fn next_shell(
    rx: &mut broadcast::Receiver<TrayShellEvent>,
    mut matches: impl FnMut(&TrayShellEvent) -> bool,
) -> TrayShellEvent {
    tokio::time::timeout(DEADLINE, async {
        loop {
            match rx.recv().await {
                Ok(event) if matches(&event) => return event,
                Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                Err(broadcast::error::RecvError::Closed) => panic!("shell channel closed"),
            }
        }
    })
    .await
    .expect("expected shell event never arrived")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn native_tray_menu_actions_slices_and_driver_work_end_to_end() {
    let driver = RecordingDriver::default();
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

    let mut shell = fixture.host.tray_events();
    let mut mp_cmds = fixture.host.miniplayer().subscribe();
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(
        &mut socket,
        &[
            SLICE_KEY,
            MINIPLAYER_SLICE_KEY,
            sc_settings::SLICE_KEY,
            UI_ROUTE_KEY,
            OPEN_PLAYLIST_PICKER_EVENT,
        ],
    )
    .await;
    assert_eq!(slice(&snapshot, MINIPLAYER_SLICE_KEY)["open"], false);

    let act = |a| fixture.host.execute_tray_menu_action(a);
    act(NativeMenuAction::ToggleMiniPlayer);
    let cmd = tokio::time::timeout(DEADLINE, mp_cmds.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(cmd, MiniPlayerCommand::Toggle);
    let _ = next_shell(&mut shell, |e| matches!(e, TrayShellEvent::HideMenu)).await;

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({"disable_mini_player": true}),
        )
        .await;
    assert!(!fixture.host.miniplayer().enabled());
    assert!(
        NativeMenuModel::from_store(fixture.host.app().store(), "9.1.0", now_epoch_ms())
            .disable_mini_player
    );
    for method in [
        "miniplayer.open",
        "miniplayer.toggle",
        "miniplayer.toggle_mode",
    ] {
        let err = fixture
            .host
            .app()
            .dispatch(method, Value::Null)
            .await
            .unwrap_err();
        assert_eq!(err.code, "mini_player_disabled");
    }
    act(NativeMenuAction::ToggleMiniPlayer);
    fixture.host.miniplayer().open();
    assert!(matches!(
        mp_cmds.try_recv(),
        Err(tokio::sync::broadcast::error::TryRecvError::Empty)
    ));
    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({"disable_mini_player": false}),
        )
        .await;
    assert!(fixture.host.miniplayer().enabled());
    fixture.host.miniplayer().set_open_state(true);
    assert_eq!(
        next_slice(&mut socket, MINIPLAYER_SLICE_KEY).await["open"],
        true
    );
    assert!(
        NativeMenuModel::from_store(fixture.host.app().store(), "9.1.0", now_epoch_ms())
            .mini_player_open
    );
    fixture.host.miniplayer().set_open_state(false);
    assert_eq!(
        next_slice(&mut socket, MINIPLAYER_SLICE_KEY).await["open"],
        false
    );

    act(NativeMenuAction::OpenRoute("settings".to_owned()));
    let route = next_slice(&mut socket, UI_ROUTE_KEY).await;
    assert_eq!(route["pathname"], "/settings");
    assert_eq!(route["nav"], 1);
    let _ = next_shell(&mut shell, |e| matches!(e, TrayShellEvent::ShowWindow)).await;

    for (action, expect_show) in [
        (NativeMenuAction::OpenApp, true),
        (NativeMenuAction::Hide, false),
        (NativeMenuAction::OpenImportDialog, true),
        (NativeMenuAction::OpenStar, true),
    ] {
        act(action);
        if expect_show {
            let _ = next_shell(&mut shell, |e| matches!(e, TrayShellEvent::ShowWindow)).await;
        }
        let _ = next_shell(&mut shell, |e| matches!(e, TrayShellEvent::HideMenu)).await;
    }

    fixture
        .rpc(
            &cookie,
            "ui.open_playlist_picker",
            json!({ "urn": "soundcloud:tracks:42" }),
        )
        .await;
    assert_eq!(
        next_ws_event(&mut socket, OPEN_PLAYLIST_PICKER_EVENT).await,
        json!({ "urn": "soundcloud:tracks:42" })
    );
    let _ = next_shell(&mut shell, |e| matches!(e, TrayShellEvent::ShowWindow)).await;

    act(NativeMenuAction::Quit);
    let _ = next_shell(&mut shell, |e| matches!(e, TrayShellEvent::Quit)).await;

    let legacy_path = format!("{}/{}_{}.html", fixture.base, "tray", "menu").replace('_', "-");
    let gone = fixture.client.get(legacy_path).send().await.unwrap();
    assert_eq!(gone.status(), StatusCode::NOT_FOUND);

    fixture
        .host
        .app()
        .state::<Auth>()
        .set_session("fake-session-for-tests")
        .await
        .unwrap();
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({
                "track": {
                    "id": 1,
                    "urn": "soundcloud:tracks:1",
                    "title": "Nightcall",
                    "duration": 60000,
                    "user": { "id": 7, "urn": "soundcloud:users:7", "username": "Kavinsky" },
                },
                "queue": [],
            }),
        )
        .await;
    eventually("tooltip and native model reflect Nightcall", || {
        let driver = driver.clone();
        let store = fixture.host.app().store().clone();
        async move {
            let tip_ok = driver
                .tooltips
                .lock()
                .unwrap()
                .iter()
                .any(|tip| tip.contains("Nightcall") && tip.contains("Kavinsky"));
            let model = NativeMenuModel::from_store(&store, "9.1.0", now_epoch_ms());
            tip_ok
                && model
                    .now_playing
                    .as_ref()
                    .is_some_and(|np| np.title == "Nightcall" && np.artist == "Kavinsky")
        }
    })
    .await;

    fixture.host.app().state::<Player>().sleep_at_track_end();
    fixture.host.sync_tray_menu_activity();
    assert!(
        NativeMenuModel::from_store(fixture.host.app().store(), "9.1.0", now_epoch_ms())
            .sleep
            .is_some()
    );
    fixture
        .host
        .execute_tray_menu_action(NativeMenuAction::CancelSleep);
    fixture.host.sync_tray_menu_activity();
    assert!(
        NativeMenuModel::from_store(fixture.host.app().store(), "9.1.0", now_epoch_ms())
            .sleep
            .is_none()
    );

    let settings = fixture.host.app().state::<SettingsHandle>().clone();
    fixture
        .host
        .execute_tray_menu_action(NativeMenuAction::SetQuality(MenuQuality::Sq));
    assert_eq!(settings.get().stream_quality, StreamQuality::Sq);
    fixture
        .host
        .execute_tray_menu_action(NativeMenuAction::SetQuality(MenuQuality::Uq));
    assert_eq!(settings.get().stream_quality, StreamQuality::Sq);
    fixture
        .host
        .execute_tray_menu_action(NativeMenuAction::SetQuality(MenuQuality::Hq));
    assert_eq!(settings.get().stream_quality, StreamQuality::Hq);

    fixture
        .host
        .execute_tray_menu_action(NativeMenuAction::TogglePlay);
    eventually("toggle play pauses playback", || {
        let store = fixture.host.app().store().clone();
        async move {
            NativeMenuModel::from_store(&store, "9.1.0", now_epoch_ms())
                .now_playing
                .is_some_and(|np| !np.playing)
        }
    })
    .await;
    fixture
        .host
        .execute_tray_menu_action(NativeMenuAction::Seek(5.0));
    eventually("seek moves clock position", || {
        let store = fixture.host.app().store().clone();
        async move {
            NativeMenuModel::from_store(&store, "9.1.0", now_epoch_ms())
                .now_playing
                .is_some_and(|np| np.position_sec >= 4.0)
        }
    })
    .await;
    for action in [
        NativeMenuAction::PlayMyWave,
        NativeMenuAction::ToggleLike {
            urn: "soundcloud:tracks:1".into(),
            on: true,
        },
        NativeMenuAction::Next,
        NativeMenuAction::Prev,
        NativeMenuAction::CancelBulk,
        NativeMenuAction::CancelImport,
        NativeMenuAction::CancelExport,
        NativeMenuAction::CancelUpload("u1".into()),
        NativeMenuAction::RetryUpload("u1".into()),
        NativeMenuAction::RetrySync,
        NativeMenuAction::LeaveRoom,
        NativeMenuAction::InstallUpdate,
    ] {
        fixture.host.execute_tray_menu_action(action);
    }

    event_tx
        .send(RawTrayEvent::Menu(MenuItemId::QualitySq))
        .unwrap();
    eventually("linux quality radio updates streamQuality to Sq", || {
        let settings = settings.clone();
        async move { settings.get().stream_quality == StreamQuality::Sq }
    })
    .await;
}
