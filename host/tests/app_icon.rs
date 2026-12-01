mod common;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use common::{eventually, next_slice, slice, subscribe};
use reqwest::StatusCode;
use scd_app_icon::{
    APP_ICON_EXTENSIONS, AppIconConfig, IconDriver, MEDIA_ROUTE, SLICE_KEY, TRAY_SIZE, default_png,
};
use scd_dialogs::{DialogMode, DialogRunner, DialogSpec, DialogsConfig};
use scd_tray::{MenuChange, TrayBackend, TrayConfig, TrayDriver, TrayIconImage};
use serde_json::json;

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

    fn take_icons(&self) -> Vec<TrayIconImage> {
        std::mem::take(&mut self.icons.lock().unwrap())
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
struct RecordingIconDriver {
    applied: Arc<Mutex<Vec<bool>>>,
}

impl RecordingIconDriver {
    fn applied(&self) -> Vec<bool> {
        self.applied.lock().unwrap().clone()
    }
}

impl IconDriver for RecordingIconDriver {
    fn apply(&self, icon: Option<&scd_app_icon::RgbaImage>) -> Result<(), String> {
        self.applied.lock().unwrap().push(icon.is_some());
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

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn app_icon_rpc_updates_slice_media_route_and_tray_icon() {
    let tray = RecordingTray::default();
    let icon_driver = RecordingIconDriver::default();
    let dialog = NativeDialog::default();
    let tray_for_host = tray.clone();
    let icon_for_host = icon_driver.clone();
    let runner = dialog.runner();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.tray = TrayConfig::custom(Box::new(tray_for_host), None);
            setup.app_icon = AppIconConfig::custom(Box::new(icon_for_host));
            setup.dialogs = DialogsConfig::with_runner(runner);
        },
    )
    .await;

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[SLICE_KEY]).await;
    assert_eq!(
        slice(&snapshot, SLICE_KEY),
        &json!({ "custom": false, "version": 0 })
    );

    let media_url = format!("{}/m/{MEDIA_ROUTE}/current", fixture.base);
    let initial_media = fixture
        .client
        .get(&media_url)
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(initial_media.status(), StatusCode::OK);
    assert_eq!(initial_media.headers()["content-type"], "image/png");
    assert_eq!(initial_media.bytes().await.unwrap().as_ref(), default_png());

    let picked = fixture.dir.path().join("picked.png");
    std::fs::write(&picked, RED_PNG).unwrap();

    let cancelled = fixture.rpc(&cookie, "app_icon.pick", json!({})).await;
    assert_eq!(cancelled, json!(null));
    assert!(icon_driver.applied().is_empty());

    *dialog.answer.lock().unwrap() = vec![picked];
    let label = json!({ "dialog": { "label": "Images" } });
    let set_out = fixture.rpc(&cookie, "app_icon.pick", label).await;
    assert_eq!(set_out, json!({ "custom": true, "version": 1 }));
    {
        let seen = dialog.seen.lock().unwrap();
        assert_eq!(seen.len(), 2);
        assert!(seen.iter().all(|spec| spec.mode == DialogMode::File));
        let filter = seen[1].filter.as_ref().unwrap();
        assert_eq!(filter.label, "Images");
        assert_eq!(filter.extensions, APP_ICON_EXTENSIONS);
        assert_eq!(
            seen[0].filter.as_ref().unwrap().label,
            "*.png, *.jpg, *.jpeg, *.webp"
        );
    }
    assert_eq!(
        next_slice(&mut socket, SLICE_KEY).await,
        json!({ "custom": true, "version": 1 })
    );
    assert_eq!(icon_driver.applied(), vec![true]);

    eventually("tray icon follows custom app icon", || {
        let tray = tray.clone();
        async move {
            tray.icons().last().is_some_and(|icon| {
                icon.width == TRAY_SIZE
                    && icon.height == TRAY_SIZE
                    && icon.rgba[..4] == [255, 0, 0, 255]
            })
        }
    })
    .await;
    tray.take_icons();

    let custom_media = fixture
        .client
        .get(&media_url)
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(custom_media.status(), StatusCode::OK);
    let custom_bytes = custom_media.bytes().await.unwrap();
    assert_ne!(custom_bytes.as_ref(), default_png());

    let reset_out = fixture.rpc(&cookie, "app_icon.reset", json!(null)).await;
    assert_eq!(reset_out, json!({ "custom": false, "version": 2 }));
    assert_eq!(
        next_slice(&mut socket, SLICE_KEY).await,
        json!({ "custom": false, "version": 2 })
    );
    assert_eq!(icon_driver.applied(), vec![true, false]);

    eventually("tray icon restores default on reset", || {
        let tray = tray.clone();
        async move {
            tray.icons().last().is_some_and(|icon| {
                icon.width == TRAY_SIZE
                    && icon.height == TRAY_SIZE
                    && icon.rgba[..4] != [255, 0, 0, 255]
            })
        }
    })
    .await;

    let reset_media = fixture
        .client
        .get(&media_url)
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(reset_media.status(), StatusCode::OK);
    assert_eq!(reset_media.bytes().await.unwrap().as_ref(), default_png());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn saved_custom_icon_restores_once_at_start_without_reapplying_tray() {
    let tray = RecordingTray::default();
    let icon_driver = RecordingIconDriver::default();
    let tray_for_host = tray.clone();
    let icon_for_host = icon_driver.clone();
    let fixture = common::start_custom(
        |dir| {
            std::fs::write(dir.join("app-icon.png"), RED_PNG).unwrap();
        },
        move |setup| {
            setup.tray = TrayConfig::custom(Box::new(tray_for_host), None);
            setup.app_icon = AppIconConfig::custom(Box::new(icon_for_host));
        },
    )
    .await;

    assert_eq!(
        fixture.host.app_icon().state(),
        scd_app_icon::AppIconState {
            custom: true,
            version: 0,
        }
    );
    eventually("saved icon applied once at startup", || {
        let icon_driver = icon_driver.clone();
        async move { icon_driver.applied() == vec![true] }
    })
    .await;
    assert!(tray.icons().is_empty());
}
