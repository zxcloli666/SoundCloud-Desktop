mod common;

use std::time::Duration;

use common::{build_in, solid_png, tempdir};
use sc_app::testing::Asked;
use sc_app::{Body, FileFilter, OpenSpec, PickKind, Request};
use scd_app_icon::{
    APP_ICON_EXTENSIONS, AppIconState, MEDIA_ROUTE, SLICE_KEY, TRAY_SIZE, decode, default_png,
};
use serde_json::json;

fn slice_state(app: &sc_app::App) -> AppIconState {
    let value = app
        .store()
        .snapshot(&[SLICE_KEY.to_owned()])
        .slices
        .into_iter()
        .find(|slice| &*slice.key == SLICE_KEY)
        .unwrap()
        .value
        .as_ref()
        .clone();
    serde_json::from_value(value).unwrap()
}

async fn wait_for_applied(driver: &common::RecordingDriver, expected: usize) {
    for _ in 0..100 {
        if driver.applied_len() >= expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("driver never reached {expected} applies");
}

#[tokio::test]
async fn stores_icon_and_restores_on_next_start() {
    let dir = tempdir();
    let input = dir.path().join("picked.png");
    std::fs::write(&input, solid_png(9)).unwrap();

    {
        let harness = build_in(dir.path());
        assert_eq!(
            slice_state(&harness.app),
            AppIconState {
                custom: false,
                version: 0,
            }
        );
        assert!(harness.driver.take_applied().is_empty());

        let out: AppIconState =
            serde_json::from_value(harness.pick(&input).await.unwrap()).unwrap();
        assert_eq!(
            out,
            AppIconState {
                custom: true,
                version: 1,
            }
        );
        assert_eq!(slice_state(&harness.app), out);
        assert_eq!(harness.driver.take_applied(), vec![Some([9, 10, 20, 255])]);
        assert!(dir.path().join("app-icon.png").exists());
    }

    let restarted = build_in(dir.path());
    assert_eq!(
        slice_state(&restarted.app),
        AppIconState {
            custom: true,
            version: 0,
        }
    );
    wait_for_applied(&restarted.driver, 1).await;
    assert_eq!(
        restarted.driver.take_applied(),
        vec![Some([9, 10, 20, 255])]
    );

    let tray = restarted.handle.tray_icon();
    assert_eq!((tray.width, tray.height), (TRAY_SIZE, TRAY_SIZE));
    assert_eq!(&tray.rgba[..4], &[9, 10, 20, 255]);
}

#[tokio::test]
async fn the_same_icon_is_not_applied_twice() {
    let dir = tempdir();
    let harness = build_in(dir.path());
    let file_a = dir.path().join("a.png");
    let file_b = dir.path().join("b.png");
    std::fs::write(&file_a, solid_png(1)).unwrap();
    std::fs::write(&file_b, solid_png(1)).unwrap();

    let reset_noop: AppIconState = serde_json::from_value(
        harness
            .app
            .dispatch("app_icon.reset", serde_json::Value::Null)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        reset_noop,
        AppIconState {
            custom: false,
            version: 0,
        }
    );
    assert!(harness.driver.take_applied().is_empty());

    let first: AppIconState = serde_json::from_value(harness.pick(&file_a).await.unwrap()).unwrap();
    assert_eq!(
        first,
        AppIconState {
            custom: true,
            version: 1
        }
    );
    assert_eq!(harness.driver.take_applied(), vec![Some([1, 10, 20, 255])]);

    let second: AppIconState =
        serde_json::from_value(harness.pick(&file_b).await.unwrap()).unwrap();
    assert_eq!(second, first);
    assert!(harness.driver.take_applied().is_empty());

    let reset: AppIconState = serde_json::from_value(
        harness
            .app
            .dispatch("app_icon.reset", serde_json::Value::Null)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        reset,
        AppIconState {
            custom: false,
            version: 2,
        }
    );
    assert_eq!(harness.driver.take_applied(), vec![None]);

    let reset_again: AppIconState = serde_json::from_value(
        harness
            .app
            .dispatch("app_icon.reset", serde_json::Value::Null)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(reset_again, reset);
    assert!(harness.driver.take_applied().is_empty());
}

#[tokio::test]
async fn a_broken_or_missing_picture_leaves_the_old_icon() {
    let dir = tempdir();
    let harness = build_in(dir.path());
    let good = dir.path().join("good.png");
    let broken = dir.path().join("broken.png");
    let empty = dir.path().join("empty.png");
    std::fs::write(&good, solid_png(5)).unwrap();
    std::fs::write(&broken, b"not a picture").unwrap();
    std::fs::write(&empty, b"").unwrap();

    harness.pick(&good).await.unwrap();
    assert_eq!(harness.driver.take_applied(), vec![Some([5, 10, 20, 255])]);

    let broken_err = harness.pick(&broken).await.unwrap_err();
    assert_eq!(broken_err.code, "unsupported_format");

    let empty_err = harness.pick(&empty).await.unwrap_err();
    assert_eq!(empty_err.code, "empty");

    let missing_err = harness
        .pick(&dir.path().join("nope.png"))
        .await
        .unwrap_err();
    assert_eq!(missing_err.code, "io");

    assert!(harness.driver.take_applied().is_empty());
    assert_eq!(
        slice_state(&harness.app),
        AppIconState {
            custom: true,
            version: 1,
        }
    );
    assert_eq!(
        decode(&harness.handle.current_png())
            .unwrap()
            .get_pixel(0, 0)
            .0[0],
        5
    );

    let same = harness.pick(&good).await.unwrap();
    assert_eq!(
        serde_json::from_value::<AppIconState>(same).unwrap(),
        AppIconState {
            custom: true,
            version: 1,
        }
    );
    assert!(harness.driver.take_applied().is_empty());
}

#[tokio::test]
async fn media_route_serves_current_icon_and_resets_to_default() {
    let dir = tempdir();
    let harness = build_in(dir.path());
    let response = harness
        .app
        .serve(
            MEDIA_ROUTE,
            Request {
                path: "current".into(),
                ..Request::default()
            },
        )
        .await;
    assert_eq!(response.status, 200);
    let Body::Bytes(bytes) = response.body else {
        panic!("expected bytes body");
    };
    assert_eq!(bytes.as_ref(), default_png());

    let custom_file = dir.path().join("custom.png");
    std::fs::write(&custom_file, solid_png(77)).unwrap();
    harness.handle.set_from_path(&custom_file).await.unwrap();

    let custom_response = harness
        .app
        .serve(
            MEDIA_ROUTE,
            Request {
                path: "current".into(),
                ..Request::default()
            },
        )
        .await;
    assert_eq!(custom_response.status, 200);
    let Body::Bytes(custom_bytes) = custom_response.body else {
        panic!("expected bytes body");
    };
    assert_eq!(
        decode(&custom_bytes).unwrap().get_pixel(0, 0).0,
        [77, 10, 20, 255]
    );

    let not_found = harness
        .app
        .serve(
            MEDIA_ROUTE,
            Request {
                path: "other".into(),
                ..Request::default()
            },
        )
        .await;
    assert_eq!(not_found.status, 404);

    harness.handle.attach_window(42);
    assert_eq!(harness.driver.take_windows(), vec![42]);

    harness.handle.reset().await.unwrap();
    assert!(!dir.path().join("app-icon.png").exists());
    let reset_response = harness
        .app
        .serve(
            MEDIA_ROUTE,
            Request {
                path: "current".into(),
                ..Request::default()
            },
        )
        .await;
    let Body::Bytes(reset_bytes) = reset_response.body else {
        panic!("expected bytes body");
    };
    assert_eq!(reset_bytes.as_ref(), default_png());
}

#[tokio::test]
async fn a_cancelled_pick_keeps_the_icon_and_the_dialog_gets_the_image_list() {
    let dir = tempdir();
    let harness = build_in(dir.path());
    harness.picker.cancel();
    let dialog = json!({ "dialog": { "title": "App icon", "label": "Images" } });
    let cancelled = harness.app.dispatch("app_icon.pick", dialog).await.unwrap();
    assert_eq!(cancelled, serde_json::Value::Null);
    assert!(harness.driver.take_applied().is_empty());
    assert!(!dir.path().join("app-icon.png").exists());
    assert_eq!(
        slice_state(&harness.app),
        AppIconState {
            custom: false,
            version: 0,
        }
    );
    assert_eq!(
        harness.picker.asked(),
        [Asked::Open(OpenSpec {
            kind: PickKind::File,
            title: Some("App icon".into()),
            filter: Some(FileFilter::new(Some("Images".into()), &APP_ICON_EXTENSIONS)),
            directory: None,
        })]
    );
}
