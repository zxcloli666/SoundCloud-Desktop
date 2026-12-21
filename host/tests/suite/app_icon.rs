use crate::common;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use common::{eventually, next_slice, slice, subscribe};
use reqwest::StatusCode;
use sc_app_icon::{AppIconDriver, Icon, STATE_KEY};
use scd_app_icon::AppIconConfig;
use scd_dialogs::{DialogMode, DialogRunner, DialogSpec, DialogsConfig};
use scd_tray::{MenuChange, TrayBackend, TrayConfig, TrayDriver, TrayIconImage};
use serde_json::json;

const TRAY_SIZE: u32 = 64;

const RED_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0,
    0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 248, 207, 192, 240, 31, 0,
    5, 0, 1, 255, 137, 153, 61, 29, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

#[derive(Clone, Default)]
struct RecordingTray {
    icons: Arc<Mutex<Vec<TrayIconImage>>>,
}

impl RecordingTray {
    fn icons(&self) -> Vec<TrayIconImage> {
        self.icons.lock().unwrap().clone()
    }
}

impl TrayDriver for RecordingTray {
    fn backend(&self) -> TrayBackend {
        TrayBackend::Native
    }

    fn available(&self) -> bool {
        true
    }

    fn apply_menu(&self, _changes: &[MenuChange]) {}

    fn set_icon(&self, icon: &TrayIconImage) {
        self.icons.lock().unwrap().push(icon.clone());
    }

    fn set_tooltip(&self, _tooltip: &str) {}
}

#[derive(Clone, Default)]
struct FakeDriver {
    applied: Arc<Mutex<Vec<String>>>,
}

impl FakeDriver {
    fn applied(&self) -> Vec<String> {
        self.applied.lock().unwrap().clone()
    }
}

impl AppIconDriver for FakeDriver {
    fn allows_custom(&self) -> bool {
        true
    }

    fn apply(&self, icon: &Icon) -> Result<(), String> {
        let name = icon.preset().unwrap_or("custom");
        self.applied.lock().unwrap().push(name.to_owned());
        Ok(())
    }
}

#[derive(Clone, Default)]
struct NativeDialog {
    answer: Arc<Mutex<Vec<PathBuf>>>,
    seen: Arc<Mutex<Vec<DialogSpec>>>,
}

impl NativeDialog {
    fn runner(&self) -> DialogRunner {
        let dialog = self.clone();
        Arc::new(move |spec| {
            dialog.seen.lock().unwrap().push(spec);
            let answer = std::mem::take(&mut *dialog.answer.lock().unwrap());
            Box::pin(async move { Ok(answer) })
        })
    }
}

fn is_red(icon: &TrayIconImage) -> bool {
    icon.width == TRAY_SIZE && icon.height == TRAY_SIZE && icon.rgba[..4] == [255, 0, 0, 255]
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_whole_choice_flow_reaches_slice_route_driver_and_tray() {
    let tray = RecordingTray::default();
    let driver = FakeDriver::default();
    let dialog = NativeDialog::default();
    let tray_for_host = tray.clone();
    let driver_for_host = driver.clone();
    let runner = dialog.runner();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.tray = TrayConfig::custom(Box::new(tray_for_host), None)
                .with_data_dir(setup.data_dir.clone());
            setup.app_icon = AppIconConfig::custom(Arc::new(driver_for_host));
            setup.dialogs = DialogsConfig::with_runner(runner);
        },
    )
    .await;

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[STATE_KEY]).await;
    let initial = slice(&snapshot, STATE_KEY);
    assert_eq!(initial["choice"], "ember");
    assert_eq!(initial["version"], 0);
    assert_eq!(initial["custom_allowed"], true);
    assert_eq!(initial["persistence"], "persistent");
    assert_eq!(
        initial["presets"].as_array().unwrap().len(),
        sc_app_icon::preset_ids().count()
    );
    eventually("the default icon is handed to the driver", || {
        let driver = driver.clone();
        async move { driver.applied() == ["ember"] }
    })
    .await;

    let current = format!("{}/m/app_icon/current", fixture.base);
    let art = format!("{}/m/app_icon/vinyl.webp", fixture.base);
    let anonymous = fixture.client.get(&current).send().await.unwrap();
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);
    let shown = fixture
        .client
        .get(&current)
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(shown.status(), StatusCode::OK);
    assert_eq!(shown.headers()["content-type"], "image/png");
    let ember_png = shown.bytes().await.unwrap();
    let preset = fixture
        .client
        .get(&art)
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(preset.status(), StatusCode::OK);
    assert_eq!(preset.headers()["content-type"], "image/webp");

    let ember_tray = fixture.host.app_icon().icon_rgba(TRAY_SIZE);
    let set = fixture
        .rpc(&cookie, "app_icon.set", json!({ "id": "vinyl" }))
        .await;
    assert_eq!(set["choice"], "vinyl");
    assert_eq!(set["version"], 1);
    assert_eq!(next_slice(&mut socket, STATE_KEY).await["choice"], "vinyl");
    assert_eq!(driver.applied(), ["ember", "vinyl"]);
    let vinyl_tray = fixture.host.app_icon().icon_rgba(TRAY_SIZE);
    assert_ne!(vinyl_tray.rgba, ember_tray.rgba);
    eventually("the tray icon follows the preset", || {
        let tray = tray.clone();
        let wanted = vinyl_tray.rgba.clone();
        async move { tray.icons().last().is_some_and(|icon| icon.rgba == wanted) }
    })
    .await;
    let vinyl_png = fixture
        .client
        .get(&current)
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap()
        .bytes()
        .await
        .unwrap();
    assert_ne!(vinyl_png, ember_png);

    let unknown = fixture
        .client
        .post(format!("{}/rpc/app_icon.set", fixture.base))
        .header("cookie", &cookie)
        .json(&json!({ "id": "nope" }))
        .send()
        .await
        .unwrap();
    assert!(!unknown.status().is_success());
    assert_eq!(driver.applied(), ["ember", "vinyl"]);

    assert_eq!(
        fixture.rpc(&cookie, "app_icon.pick", json!(null)).await,
        json!(null)
    );
    assert_eq!(dialog.seen.lock().unwrap().len(), 1);
    assert_eq!(driver.applied(), ["ember", "vinyl"]);

    let picked = fixture.dir.path().join("picked.png");
    std::fs::write(&picked, RED_PNG).unwrap();
    *dialog.answer.lock().unwrap() = vec![picked];
    let custom = fixture.rpc(&cookie, "app_icon.pick", json!(null)).await;
    assert_eq!(custom["choice"], "custom");
    assert_eq!(custom["version"], 2);
    assert!(
        dialog
            .seen
            .lock()
            .unwrap()
            .iter()
            .all(|spec| spec.mode == DialogMode::File)
    );
    assert_eq!(driver.applied(), ["ember", "vinyl", "custom"]);
    eventually("the tray icon follows the custom picture", || {
        let tray = tray.clone();
        async move { tray.icons().last().is_some_and(is_red) }
    })
    .await;
    assert!(fixture.dir.path().join("app-icon.png").exists());

    let reset = fixture.rpc(&cookie, "app_icon.reset", json!(null)).await;
    assert_eq!(reset["choice"], "ember");
    assert_eq!(driver.applied(), ["ember", "vinyl", "custom", "ember"]);
    eventually("the tray icon leaves the custom picture", || {
        let tray = tray.clone();
        async move { tray.icons().last().is_some_and(|icon| !is_red(icon)) }
    })
    .await;
    assert!(!fixture.dir.path().join("app-icon.png").exists());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_saved_custom_picture_is_restored_once_at_start() {
    let driver = FakeDriver::default();
    let driver_for_host = driver.clone();
    let fixture = common::start_custom(
        |dir| std::fs::write(dir.join("app-icon.png"), RED_PNG).unwrap(),
        move |setup| setup.app_icon = AppIconConfig::custom(Arc::new(driver_for_host)),
    )
    .await;

    assert_eq!(fixture.host.app_icon().state().choice, "custom");
    eventually("the saved picture is applied once", || {
        let driver = driver.clone();
        async move { driver.applied() == ["custom"] }
    })
    .await;
    assert!(is_red_rgba(
        &fixture.host.app_icon().icon_rgba(TRAY_SIZE).rgba
    ));
}

fn is_red_rgba(rgba: &[u8]) -> bool {
    rgba[..4] == [255, 0, 0, 255]
}
