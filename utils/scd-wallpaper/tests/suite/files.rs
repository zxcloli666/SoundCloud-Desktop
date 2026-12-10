use crate::common;

use std::fs;
use std::time::Duration;

use common::{Harness, RED_PNG};
use sc_app::testing::Asked;
use sc_app::{Body, NoPicker, Request};
use scd_wallpaper::{LIST_KEY, MEDIA_ROUTE, STATE_KEY, WallpaperConfig};
use serde_json::json;

#[tokio::test]
async fn pick_copies_into_folder_updates_slice_serves_media_and_deletes() {
    let harness = Harness::new(WallpaperConfig::disabled());
    let src = harness.dir.path().join("picked.png");
    fs::write(&src, RED_PNG).unwrap();

    harness.picker.cancel();
    assert_eq!(
        harness.wallpaper.pick(Default::default()).await.unwrap(),
        None
    );
    assert!(harness.wallpaper.list().is_empty());

    harness.picker.answer([src]);
    let item = harness
        .wallpaper
        .pick(sc_app::PickText {
            title: Some("Pick".to_owned()),
            label: Some("Images".to_owned()),
        })
        .await
        .unwrap()
        .unwrap();
    assert!(item.name.starts_with("wallpaper_") && item.name.ends_with(".png"));
    assert_eq!(item.url, format!("/m/{MEDIA_ROUTE}/{}", item.name));

    let asked = harness.picker.asked();
    assert_eq!(asked.len(), 2);
    let Asked::Open(spec) = &asked[1] else {
        panic!("expected open spec");
    };
    assert_eq!(spec.title.as_deref(), Some("Pick"));
    assert_eq!(
        spec.filter.as_ref().unwrap().label.as_deref(),
        Some("Images")
    );

    let state = harness.wallpaper.state();
    assert_eq!(state.name.as_deref(), Some(item.name.as_str()));
    assert_eq!(state.url.as_deref(), Some(item.url.as_str()));
    assert_eq!(harness.wallpaper.list(), vec![item.clone()]);

    let slice_val = harness.app.store().get(STATE_KEY).unwrap().value;
    assert_eq!(slice_val["url"], json!(item.url));
    let list_val = harness.app.store().get(LIST_KEY).unwrap().value;
    assert_eq!(list_val.as_array().unwrap().len(), 1);

    let served = harness
        .app
        .serve(
            MEDIA_ROUTE,
            Request {
                path: item.name.clone(),
                query: String::new(),
                headers: Vec::new(),
            },
        )
        .await;
    assert_eq!(served.status, 200);
    assert!(
        served
            .headers
            .iter()
            .any(|(k, v)| k.eq_ignore_ascii_case("content-type") && v == "image/png")
    );
    let Body::Bytes(bytes) = served.body else {
        panic!("expected bytes body");
    };
    assert_eq!(bytes, RED_PNG);

    let traversal = harness
        .app
        .serve(
            MEDIA_ROUTE,
            Request {
                path: "../secret.png".to_owned(),
                query: String::new(),
                headers: Vec::new(),
            },
        )
        .await;
    assert_eq!(traversal.status, 400);

    let after_delete = harness.wallpaper.delete(&item.name).await.unwrap();
    assert_eq!(after_delete.name, None);
    assert_eq!(after_delete.url, None);
    assert!(harness.wallpaper.list().is_empty());

    let missing = harness
        .app
        .serve(
            MEDIA_ROUTE,
            Request {
                path: item.name,
                query: String::new(),
                headers: Vec::new(),
            },
        )
        .await;
    assert_eq!(missing.status, 404);
}

#[test]
fn disabled_config_uses_no_picker_without_panicking() {
    let _ = NoPicker;
    let cfg = WallpaperConfig::disabled();
    let _ = cfg.with_poll_interval(Duration::from_secs(2));
}
