use crate::common;

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use reqwest::StatusCode;
use scd_dialogs::{DialogRunner, DialogsConfig};
use serde_json::json;

const PNG_1X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
const WOFF2_BYTES: &[u8] = b"wOF2\x00\x01\x00\x00testfontpayload";

fn queued_picker(paths: Vec<PathBuf>) -> DialogRunner {
    let queue = Arc::new(Mutex::new(VecDeque::from(paths)));
    Arc::new(move |_| {
        let next = queue.lock().unwrap().pop_front().into_iter().collect();
        Box::pin(async move { Ok(next) })
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn css_assets_and_fonts_http_routes_serve_files_and_reject_bad_paths() {
    let src = tempfile::tempdir().unwrap();
    let png_bytes = BASE64.decode(PNG_1X1).unwrap();
    let png_path = src.path().join("Hero BG!.PNG");
    std::fs::write(&png_path, &png_bytes).unwrap();
    let font_path = src.path().join("Nice_Font.woff2");
    std::fs::write(&font_path, WOFF2_BYTES).unwrap();

    let runner = queued_picker(vec![png_path, font_path]);
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.dialogs = DialogsConfig::with_runner(runner);
        },
    )
    .await;
    let cookie = fixture.login().await;

    let added = fixture
        .rpc(&cookie, "themes.css_asset_add", json!({}))
        .await;
    let asset_url = added["url"].as_str().unwrap();
    assert_eq!(asset_url, "/m/css_assets/hero-bg.png");

    let ok_asset = fixture
        .client
        .get(format!("{}{asset_url}", fixture.base))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(ok_asset.status(), StatusCode::OK);
    assert_eq!(ok_asset.headers()["content-type"], "image/png");
    assert_eq!(ok_asset.headers()["x-content-type-options"], "nosniff");
    assert_eq!(ok_asset.headers()["cache-control"], "no-store");
    assert_eq!(
        ok_asset.bytes().await.unwrap().as_ref(),
        png_bytes.as_slice()
    );

    let unauth_asset = fixture
        .client
        .get(format!("{}{asset_url}", fixture.base))
        .send()
        .await
        .unwrap();
    assert_eq!(unauth_asset.status(), StatusCode::UNAUTHORIZED);

    let missing_asset = fixture
        .client
        .get(format!("{}/m/css_assets/missing.png", fixture.base))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(missing_asset.status(), StatusCode::NOT_FOUND);

    let bad_ext_asset = fixture
        .client
        .get(format!("{}/m/css_assets/evil.html", fixture.base))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(bad_ext_asset.status(), StatusCode::NOT_FOUND);

    let traversal_asset = fixture
        .client
        .get(format!("{}/m/css_assets/..%2Fsecret.png", fixture.base))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(traversal_asset.status(), StatusCode::BAD_REQUEST);

    let font = fixture.rpc(&cookie, "themes.font_pick", json!({})).await;
    let font_url = font["custom_url"].as_str().unwrap();
    assert_eq!(font_url, "/m/fonts/Nice-Font.woff2");

    let ok_font = fixture
        .client
        .get(format!("{}{font_url}", fixture.base))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(ok_font.status(), StatusCode::OK);
    assert_eq!(ok_font.headers()["content-type"], "font/woff2");
    assert_eq!(ok_font.headers()["x-content-type-options"], "nosniff");
    assert_eq!(ok_font.headers()["cache-control"], "no-store");
    assert_eq!(ok_font.bytes().await.unwrap().as_ref(), WOFF2_BYTES);

    let unauth_font = fixture
        .client
        .get(format!("{}{font_url}", fixture.base))
        .send()
        .await
        .unwrap();
    assert_eq!(unauth_font.status(), StatusCode::UNAUTHORIZED);

    let missing_font = fixture
        .client
        .get(format!("{}/m/fonts/missing.woff2", fixture.base))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(missing_font.status(), StatusCode::NOT_FOUND);

    let bad_ext_font = fixture
        .client
        .get(format!("{}/m/fonts/bad.txt", fixture.base))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(bad_ext_font.status(), StatusCode::NOT_FOUND);

    let traversal_font = fixture
        .client
        .get(format!("{}/m/fonts/..%2Fsecret.woff2", fixture.base))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(traversal_font.status(), StatusCode::BAD_REQUEST);
}
