use crate::common;

use std::fs;

use common::{FakeRelay, Harness};
use sc_store::Store;
use scd_settings::WALLHAVEN_API_KEY;
use scd_wallpaper::{WallpaperConfig, WallpaperSearchQuery, WallpaperSource};
use serde_json::json;
use tokio::runtime::Handle;

#[tokio::test]
async fn wallhaven_api_key_moves_from_legacy_settings_to_keychain_once() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("data");
    fs::create_dir_all(&data_dir).unwrap();
    let legacy = json!({
        "state": {
            "wallhavenApiKey": "wh-secret-token-123"
        },
        "version": 27
    });
    fs::write(data_dir.join("sc-settings.json"), legacy.to_string()).unwrap();

    let relay = FakeRelay::start(|_| {
        let body = json!({ "data": [], "meta": { "last_page": 1 } });
        (
            200,
            "application/json".to_owned(),
            body.to_string().into_bytes(),
        )
    })
    .await;

    let harness =
        Harness::with_dir_and_upstream(dir, WallpaperConfig::disabled(), relay.url.clone());
    assert!(harness.wallpaper.state().wallhaven_key_set);
    assert_eq!(
        harness
            .desktop
            .wallhaven_api_key()
            .unwrap()
            .as_deref()
            .map(String::as_str),
        Some("wh-secret-token-123")
    );
    harness.desktop.flush().await.unwrap();
    let persisted = fs::read_to_string(data_dir.join("state/desktop-settings.json")).unwrap();
    assert!(!persisted.contains("wh-secret-token-123"));
    assert!(!persisted.contains("\"wallhavenApiKey\""));

    let out = harness
        .wallpaper
        .search(
            WallpaperSearchQuery {
                source: WallpaperSource::Wallhaven,
                query: String::new(),
                category: None,
                color: None,
                adult: true,
            },
            None,
            false,
        )
        .await
        .unwrap();
    assert!(out.adult_active);
    assert!(!out.adult_needs_key);
    let sent = &relay.requests()[0].target_url;
    assert!(sent.contains("purity=111"), "{sent}");
    assert!(sent.contains("apikey=wh-secret-token-123"), "{sent}");

    let keychain = harness.desktop.keychain().clone();
    assert!(keychain.get_secret(WALLHAVEN_API_KEY).unwrap().is_some());
    harness.wallpaper.set_api_key("").unwrap();
    harness.desktop.flush().await.unwrap();
    assert!(!harness.wallpaper.state().wallhaven_key_set);
    assert!(keychain.get_secret(WALLHAVEN_API_KEY).unwrap().is_none());

    let store = Store::new(data_dir.join("state"), Handle::current());
    let reopened =
        scd_settings::open(&store, &keychain, Some(&data_dir.join("sc-settings.json"))).unwrap();
    assert!(!reopened.get().wallhaven_api_key_set);
    assert!(keychain.get_secret(WALLHAVEN_API_KEY).unwrap().is_none());
}
