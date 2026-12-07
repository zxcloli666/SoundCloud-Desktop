mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{eventually, next, next_slice, slice, subscribe};
use reqwest::StatusCode;
use sc_settings::{SettingsHandle, StreamQuality};
use scd_host::OPEN_PLAYLIST_PICKER_EVENT;
use scd_tray::{
    MenuChange, MenuItemId, NAVIGATE_EVENT, PopoverTrigger, RawTrayEvent, SLICE_KEY, TrayBackend,
    TrayConfig, TrayDriver, TrayIconImage, TrayRect, TrayShellEvent,
};
use serde_json::{Value, json};
use tokio::sync::{broadcast, mpsc};

const DEADLINE: Duration = Duration::from_secs(30);

#[derive(Clone)]
struct RecordingDriver {
    tooltips: Arc<Mutex<Vec<String>>>,
}

impl RecordingDriver {
    fn new() -> Self {
        Self {
            tooltips: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl TrayDriver for RecordingDriver {
    fn backend(&self) -> TrayBackend {
        TrayBackend::Native
    }

    fn available(&self) -> bool {
        true
    }

    fn apply_menu(&self, _changes: &[MenuChange]) {}

    fn set_icon(&self, _icon: &TrayIconImage) {}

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

async fn next_ws_event(socket: &mut common::Socket, expected: &str) -> Value {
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
async fn tray_menu_rpcs_events_shell_and_url_work_end_to_end() {
    let driver = RecordingDriver::new();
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
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(
        &mut socket,
        &[
            SLICE_KEY,
            sc_settings::SLICE_KEY,
            NAVIGATE_EVENT,
            OPEN_PLAYLIST_PICKER_EVENT,
        ],
    )
    .await;
    assert_eq!(slice(&snapshot, SLICE_KEY)["popoverOpen"], false);

    fixture
        .rpc(&cookie, "tray.toggle_popover", json!(null))
        .await;
    let opened = next_slice(&mut socket, SLICE_KEY).await;
    assert_eq!(opened["popoverOpen"], true);
    let shell_toggle = next_shell(&mut shell, |e| {
        matches!(
            e,
            TrayShellEvent::TogglePopover {
                trigger: PopoverTrigger::Menu,
                ..
            }
        )
    })
    .await;
    assert!(matches!(shell_toggle, TrayShellEvent::TogglePopover { .. }));

    fixture
        .rpc(&cookie, "tray.toggle_popover", json!(null))
        .await;
    let closed = next_slice(&mut socket, SLICE_KEY).await;
    assert_eq!(closed["popoverOpen"], false);

    fixture
        .rpc(&cookie, "tray.open_route", json!({ "route": "settings" }))
        .await;
    let nav_payload = next_ws_event(&mut socket, NAVIGATE_EVENT).await;
    assert_eq!(nav_payload, json!({ "route": "settings" }));
    let showed = next_shell(&mut shell, |e| matches!(e, TrayShellEvent::ShowWindow)).await;
    assert_eq!(showed, TrayShellEvent::ShowWindow);
    let navigated = next_shell(&mut shell, |e| matches!(e, TrayShellEvent::Navigate { .. })).await;
    assert_eq!(
        navigated,
        TrayShellEvent::Navigate {
            route: "settings".into(),
        }
    );

    fixture.rpc(&cookie, "tray.hide_menu", json!(null)).await;
    let hidden = next_shell(&mut shell, |e| matches!(e, TrayShellEvent::HideMenu)).await;
    assert_eq!(hidden, TrayShellEvent::HideMenu);

    fixture
        .rpc(
            &cookie,
            "ui.open_playlist_picker",
            json!({ "urn": "soundcloud:tracks:42" }),
        )
        .await;
    let picker = next_ws_event(&mut socket, OPEN_PLAYLIST_PICKER_EVENT).await;
    assert_eq!(picker, json!({ "urn": "soundcloud:tracks:42" }));
    let raised = next_shell(&mut shell, |e| matches!(e, TrayShellEvent::ShowWindow)).await;
    assert_eq!(raised, TrayShellEvent::ShowWindow);

    fixture.rpc(&cookie, "tray.quit", json!(null)).await;
    let quit = next_shell(&mut shell, |e| matches!(e, TrayShellEvent::Quit)).await;
    assert_eq!(quit, TrayShellEvent::Quit);

    let menu_url = fixture.host.issue_tray_menu_url();
    let (page_url, token) = menu_url
        .split_once("#t=")
        .expect("menu url must carry #t= token");
    assert!(page_url.ends_with("/tray-menu.html"), "{page_url}");
    let page = fixture.client.get(page_url).send().await.unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    let body = page.text().await.unwrap();
    assert!(body.contains("tray-menu-root"), "{body}");

    let auth = fixture
        .client
        .post(format!("{}/auth", fixture.base))
        .json(&json!({ "token": token }))
        .send()
        .await
        .unwrap();
    assert_eq!(auth.status(), StatusCode::NO_CONTENT);
    let menu_cookie = auth.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let status = fixture.rpc(&menu_cookie, "tray.status", json!(null)).await;
    assert_eq!(status["available"], true);
    assert_eq!(status["popoverOpen"], false);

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
    eventually("tooltip updates with now playing line", || {
        let driver = driver.clone();
        async move {
            driver
                .tooltips
                .lock()
                .unwrap()
                .iter()
                .any(|tip| tip.contains("Nightcall") && tip.contains("Kavinsky"))
        }
    })
    .await;

    event_tx
        .send(RawTrayEvent::Menu(MenuItemId::QualitySq))
        .unwrap();
    let settings = fixture.host.app().state::<SettingsHandle>().clone();
    eventually("linux quality radio updates streamQuality to Sq", || {
        let settings = settings.clone();
        async move { settings.get().stream_quality == StreamQuality::Sq }
    })
    .await;

    event_tx
        .send(RawTrayEvent::Menu(MenuItemId::QualityUq))
        .unwrap();
    event_tx
        .send(RawTrayEvent::Menu(MenuItemId::QualityHq))
        .unwrap();
    eventually("quality switches to Hq while Uq is disallowed", || {
        let settings = settings.clone();
        async move { settings.get().stream_quality == StreamQuality::Hq }
    })
    .await;
}
