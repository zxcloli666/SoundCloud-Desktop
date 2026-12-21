use crate::common;

use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};

use common::{eventually, next_slice, slice, subscribe};
use reqwest::StatusCode;
use scd_themes::{
    ACTIVE_KEY, CATALOG_KEY, CUSTOM_CSS_KEY, INSTALLED_KEY, LOOK_KEY, THEME_FILES_ROUTE,
    ThemesConfig,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const REV: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const CSS: &[u8] = b"[data-ui=\"app\"]{background:url(assets/stars.svg)}";
const SVG: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><circle r=\"2\"/></svg>";

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

async fn start_catalog_server() -> (String, tokio::task::JoinHandle<()>) {
    let css_sha = sha(CSS);
    let svg_sha = sha(SVG);
    let hash = sha(b"host-theme-v1");
    let index = json!({
        "schema": 1,
        "generated": "2026-10-17T12:00:00Z",
        "rev": REV,
        "themes": [{
            "id": "midnight",
            "rev": REV,
            "name": "Midnight",
            "description": { "en": "Deep blue", "ru": "Глубокий синий" },
            "version": "1.0.0",
            "author": { "name": "Host Test", "github": "tester" },
            "license": "MIT",
            "accent": "#7aa2ff",
            "background": "#070a12",
            "font": "onest",
            "scheme": "dark",
            "updated": "2026-10-17T11:58:00Z",
            "hash": hash,
            "size": CSS.len() + SVG.len(),
            "preview": {
                "path": "preview.webp",
                "sha256": sha(b"preview"),
                "size": 7,
                "width": 1280,
                "height": 800
            },
            "css": { "path": "theme.css", "sha256": css_sha, "size": CSS.len() },
            "assets": [{ "path": "assets/stars.svg", "sha256": svg_sha, "size": SVG.len() }]
        }],
        "revoked": []
    });

    let mut map: HashMap<String, Vec<u8>> = HashMap::new();
    map.insert(
        "/refs/heads/themes-dist/v1/index.json".to_owned(),
        serde_json::to_vec(&index).unwrap(),
    );
    map.insert(format!("/{REV}/themes/midnight/theme.css"), CSS.to_vec());
    map.insert(
        format!("/{REV}/themes/midnight/assets/stars.svg"),
        SVG.to_vec(),
    );
    let files = Arc::new(Mutex::new(map));

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let task = tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            let files = Arc::clone(&files);
            tokio::spawn(async move {
                let mut buf = [0u8; 2048];
                let n = stream.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let path = req
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("");
                let body = files.lock().unwrap().get(path).cloned();
                match body {
                    Some(bytes) => {
                        let head = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            bytes.len()
                        );
                        let _ = stream.write_all(head.as_bytes()).await;
                        let _ = stream.write_all(&bytes).await;
                    }
                    None => {
                        let _ = stream
                            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                            .await;
                    }
                }
            });
        }
    });
    (format!("http://127.0.0.1:{port}"), task)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn installs_and_activates_theme_through_host_rpc_slices_and_media_route() {
    let (catalog_base, server_task) = start_catalog_server().await;
    let fixture = common::start_custom(
        |_| {},
        |setup| {
            setup.themes = ThemesConfig::system()
                .with_raw_base(catalog_base.clone())
                .with_background_sync(false);
        },
    )
    .await;

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(
        &mut socket,
        &[
            CATALOG_KEY,
            INSTALLED_KEY,
            ACTIVE_KEY,
            LOOK_KEY,
            CUSTOM_CSS_KEY,
        ],
    )
    .await;
    assert_eq!(slice(&snapshot, ACTIVE_KEY)["id"], json!(null));

    fixture
        .rpc(&cookie, "themes.refresh", json!({ "manual": true }))
        .await;
    let catalog = fixture.host.themes().catalog();
    assert_eq!(catalog.themes.len(), 1);
    assert_eq!(catalog.themes[0].id, "midnight");

    fixture
        .rpc(&cookie, "themes.install", json!({ "id": "midnight" }))
        .await;
    fixture
        .rpc(&cookie, "themes.activate", json!({ "id": "midnight" }))
        .await;

    let expected_svg = format!("{}.svg", sha(SVG));
    let expected_css_file = format!("{}.css", sha(CSS));
    loop {
        let active = next_slice(&mut socket, ACTIVE_KEY).await;
        if active["id"] == "midnight" {
            let css = active["css"].as_str().unwrap();
            assert!(
                css.contains(&format!("/m/{THEME_FILES_ROUTE}/{expected_svg}")),
                "{css}"
            );
            break;
        }
    }

    let look = fixture.host.themes().look();
    assert_eq!(look.accent, "#7aa2ff");
    assert_eq!(look.bg, "#070a12");
    assert_eq!(look.vars["--color-accent"], "#7aa2ff");

    let asset_url = format!("{}/m/{THEME_FILES_ROUTE}/{expected_svg}", fixture.base);
    let response = fixture
        .client
        .get(&asset_url)
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], "image/svg+xml");
    assert_eq!(response.headers()["x-content-type-options"], "nosniff");
    assert_eq!(
        response.headers()["cache-control"],
        "public, max-age=31536000, immutable"
    );
    assert_eq!(response.bytes().await.unwrap().as_ref(), SVG);

    let anon = fixture.client.get(&asset_url).send().await.unwrap();
    assert_eq!(anon.status(), StatusCode::UNAUTHORIZED);

    let css_url = format!("{}/m/{THEME_FILES_ROUTE}/{expected_css_file}", fixture.base);
    let css_resp = fixture
        .client
        .get(&css_url)
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(css_resp.status(), StatusCode::NOT_FOUND);

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({
                "custom_css": "@import 'https://evil.test/x.css'; [data-ui=\"sidebar\"]{opacity:0.9}",
                "custom_css_enabled": true
            }),
        )
        .await;
    eventually("custom css guarded", || async {
        let c = fixture.host.themes().custom_css();
        c.blocked_count == 1 && c.css.contains("[data-ui=\"sidebar\"]")
    })
    .await;

    let off = fixture
        .rpc(&cookie, "themes.panic_toggle", json!(null))
        .await;
    assert_eq!(off["safe_mode"], true);
    assert!(fixture.host.themes().custom_css().suppressed);
    assert_eq!(fixture.host.themes().active().id, None);

    server_task.abort();
}
