use crate::common;
use crate::ui_appearance_support;

use std::sync::Arc;
use std::time::Duration;

use common::{eventually, slice, subscribe};
use reqwest::StatusCode;
use sc_app::Change;
use scd_dialogs::{DialogRunner, DialogsConfig};
use scd_host::{
    UI_APPEARANCE_ACTIONS_KEY, UI_APPEARANCE_META_KEY, UI_APPEARANCE_THEMES_KEY, UI_LAYOUTS_KEY,
    UI_TOASTS_KEY,
};
use scd_themes::ThemesConfig;
use scd_wallpaper::{CURRENT_SEARCH_KEY, STATE_KEY, WallpaperConfig};
use serde_json::{Value, json};
use ui_appearance_support::{FakeDesktop, MockServer, PNG, seed_thumb};

async fn get_bytes(fixture: &common::Fixture, cookie: &str, path: &str) -> Vec<u8> {
    let res = fixture
        .client
        .get(format!("{}{path}", fixture.base))
        .header("cookie", cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    res.bytes().await.unwrap().to_vec()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn desktop_probe_on_show_and_open_and_current_search_slice() {
    let srv = MockServer::start().await;
    let relay_url = format!("{}/relay", srv.base);
    let wall_dir = tempfile::tempdir().unwrap();
    let os_wall = wall_dir.path().join("os.png");
    std::fs::write(&os_wall, PNG).unwrap();
    let desktop = FakeDesktop::new(None);
    let desktop_host = desktop.clone();
    let fixture = common::start_custom(
        |dir| seed_thumb(dir, "https://th.wallhaven.cc/small/wh-1.jpg"),
        move |setup| {
            setup.images_upstream = relay_url;
            setup.wallpaper = WallpaperConfig::custom(Box::new(desktop_host))
                .with_poll_interval(Duration::from_millis(40));
        },
    )
    .await;
    let cookie = fixture.login().await;

    eventually("initial desktop probe finishes unavailable", || {
        let wp = fixture.host.wallpaper().clone();
        async move { !wp.state().desktop_available && !wp.state().desktop_probing }
    })
    .await;

    desktop.set(Some(os_wall));
    fixture
        .rpc(
            &cookie,
            "ui.settings_mount",
            json!({ "active": true, "page": "appearance" }),
        )
        .await;
    eventually("desktop re-probed available on appearance open", || {
        let wp = fixture.host.wallpaper().clone();
        async move { wp.state().desktop_available }
    })
    .await;

    desktop.set(None);
    fixture
        .rpc(
            &cookie,
            "ui.settings_mount",
            json!({ "active": true, "page": "general" }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "ui.settings_mount",
            json!({ "active": true, "page": "appearance" }),
        )
        .await;
    eventually("desktop re-probed unavailable on reopen", || {
        let wp = fixture.host.wallpaper().clone();
        async move { !wp.state().desktop_available && !wp.state().desktop_probing }
    })
    .await;

    let mut socket = fixture.socket(&cookie).await;
    let snap = subscribe(
        &mut socket,
        &[STATE_KEY, CURRENT_SEARCH_KEY, UI_APPEARANCE_META_KEY],
    )
    .await;
    let meta = slice(&snap, UI_APPEARANCE_META_KEY);
    assert_eq!(meta["presets"].as_array().unwrap().len(), 5);
    assert_eq!(meta["wallpaper_colors"].as_array().unwrap().len(), 29);

    let q1 = json!({ "source": "wallhaven", "query": "neon", "category": "anime", "adult": true });
    fixture.rpc(&cookie, "wallpaper.search", q1).await;
    let cur = fixture.host.wallpaper().current_search().unwrap();
    assert_eq!(cur.items.len(), 1);
    assert_eq!(cur.items[0].id, "wh-1");
    assert!(cur.items[0].thumb_url.starts_with("/m/img/"));
    let got = get_bytes(&fixture, &cookie, &cur.items[0].thumb_url).await;
    assert_eq!(got, PNG);
    assert_eq!(cur.cursor.as_deref(), Some("2"));
    assert!(cur.adult_needs_key && !cur.adult_active);

    let q2 = json!({ "source": "wallhaven", "query": "neon", "category": "anime", "adult": true, "cursor": "2", "append": true });
    fixture.rpc(&cookie, "wallpaper.search", q2).await;
    let page2 = fixture.host.wallpaper().current_search().unwrap();
    assert_eq!(page2.items.len(), 2);
    assert_eq!(page2.items[1].id, "wh-2");

    let key_arg = json!({ "api_key": "secret-key" });
    fixture.rpc(&cookie, "wallpaper.set_api_key", key_arg).await;
    let keyed = fixture.host.wallpaper().current_search().unwrap();
    assert!(!keyed.adult_needs_key && keyed.adult_active);

    let ok_arg = json!({ "url": "https://w.wallhaven.cc/full/wh-1.png", "hit_id": "wh-1" });
    let ok = fixture
        .rpc(&cookie, "ui.appearance_wallpaper_download", ok_arg)
        .await;
    assert_eq!(ok, json!(true));
    let bad_arg = json!({ "url": "https://fail.invalid/bad.png" });
    let bad = fixture
        .rpc(&cookie, "ui.appearance_wallpaper_download", bad_arg)
        .await;
    assert_eq!(bad, json!(false));
    let toasts = fixture.host.app().store().get(UI_TOASTS_KEY).unwrap().value;
    let arr = toasts.as_array().unwrap();
    assert!(
        arr.iter()
            .any(|t| t["key"] == "wallpaper.added" && t["tone"] == "ok")
    );
    assert!(
        arr.iter()
            .any(|t| t["key"] == "wallpaper.load_error" && t["tone"] == "bad")
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn themes_preview_modal_escape_font_error_and_hidden_gating() {
    let srv = MockServer::start().await;
    let raw_base = srv.base.clone();
    let bad_font = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(bad_font.path(), b"not-a-font").unwrap();
    let bad_path = bad_font.path().to_path_buf();
    let runner: DialogRunner = Arc::new(move |_| {
        let p = bad_path.clone();
        Box::pin(async move { Ok(vec![p]) })
    });
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.themes = ThemesConfig::system()
                .with_raw_base(raw_base)
                .with_background_sync(false);
            setup.dialogs = DialogsConfig::with_runner(runner);
        },
    )
    .await;
    let cookie = fixture.login().await;
    let app = fixture.host.app().clone();
    let store = app.store().clone();

    fixture
        .rpc(&cookie, "themes.refresh", json!({ "manual": true }))
        .await;
    eventually("themes projected", || {
        let store = store.clone();
        async move {
            store
                .get(UI_APPEARANCE_THEMES_KEY)
                .is_some_and(|v| v.value["items"].as_array().is_some_and(|a| a.len() == 2))
        }
    })
    .await;
    let view = (*store.get(UI_APPEARANCE_THEMES_KEY).unwrap().value).clone();
    let bonbon = view["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == "bonbon")
        .unwrap();
    let future = view["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == "future-theme")
        .unwrap();
    assert_eq!(bonbon["description"], "Soft candy look");
    assert_eq!(bonbon["can_apply"], true);
    assert_eq!(future["compatible"], false);
    assert_eq!(future["locked"], true);
    let preview_url = bonbon["preview_url"].as_str().unwrap();
    assert_eq!(get_bytes(&fixture, &cookie, preview_url).await, PNG);

    let open = json!({ "id": "bonbon" });
    fixture.rpc(&cookie, "ui.appearance_open_theme", open).await;
    assert_eq!(
        store.get(UI_APPEARANCE_THEMES_KEY).unwrap().value["open_id"],
        "bonbon"
    );
    fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    assert_eq!(
        store.get(UI_APPEARANCE_THEMES_KEY).unwrap().value["open_id"],
        Value::Null
    );

    assert_eq!(
        fixture
            .rpc(&cookie, "ui.appearance_pick_font", json!({}))
            .await,
        json!(false)
    );
    assert_eq!(
        store.get(UI_APPEARANCE_ACTIONS_KEY).unwrap().value["font_upload_failed"],
        true
    );
    fixture
        .rpc(&cookie, "ui.appearance_clear_font_error", json!(null))
        .await;
    assert_eq!(
        store.get(UI_APPEARANCE_ACTIONS_KEY).unwrap().value["font_upload_failed"],
        false
    );

    fixture.host.set_surface("main", false);
    eventually("hidden", || {
        let app = app.clone();
        async move { !app.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(40)).await;
    let mut rx = store.bus().subscribe();
    fixture
        .rpc(&cookie, "settings.patch", json!({ "language": "ru" }))
        .await;
    fixture
        .rpc(
            &cookie,
            "ui.appearance_layout_toggle",
            json!({ "scope": "library", "id": "local" }),
        )
        .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    let mut published = Vec::new();
    while let Ok(msg) = rx.try_recv() {
        if let Change::Slice(s) = msg
            && matches!(s.key.as_ref(), UI_APPEARANCE_THEMES_KEY | UI_LAYOUTS_KEY)
        {
            published.push(s.key.as_ref().to_owned());
        }
    }
    assert!(published.is_empty());

    fixture.host.set_surface("main", true);
    eventually("rebuilt on show", || {
        let store = store.clone();
        async move {
            let t = store.get(UI_APPEARANCE_THEMES_KEY);
            let l = store.get(UI_LAYOUTS_KEY);
            t.is_some_and(|v| {
                v.value["items"].as_array().is_some_and(|a| {
                    a.iter()
                        .any(|i| i["id"] == "bonbon" && i["description"] == "Myagkiy stil")
                })
            }) && l.is_some_and(|v| v.value["library_default"] == false)
        }
    })
    .await;
}
