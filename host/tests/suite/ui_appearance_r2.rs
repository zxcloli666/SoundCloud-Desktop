use crate::common;
use crate::ui_appearance_support;

use std::sync::atomic::Ordering;
use std::time::Duration;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::Change;
use scd_host::{
    UI_APPEARANCE_META_KEY, UI_APPEARANCE_THEMES_KEY, UI_APPEARANCE_WALLPAPER_SEARCH_KEY,
    UI_LAYOUT_MENU_KEY, UI_PLAYER_BLOCK_KEY,
};
use scd_settings::SLICE_KEY as DESKTOP_KEY;
use scd_themes::ThemesConfig;
use scd_wallpaper::WallpaperConfig;
use serde_json::{Value, json};
use ui_appearance_support::{FakeDesktop, MockServer, seed_thumb};

const WS_KEY: &str = UI_APPEARANCE_WALLPAPER_SEARCH_KEY;
const ACT: &str = "ui.appearance_wallpaper_search_action";

fn slice(f: &common::Fixture, key: &str) -> Value {
    (*f.host.app().store().get(key).unwrap().value).clone()
}

async fn wait_slice(
    f: &common::Fixture,
    key: &'static str,
    label: &str,
    pred: impl Fn(&Value) -> bool + Send + Sync + 'static,
) -> Value {
    let store = f.host.app().store().clone();
    eventually(label, move || {
        let store = store.clone();
        let ok = store.get(key).is_some_and(|v| pred(&v.value));
        async move { ok }
    })
    .await;
    slice(f, key)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn wallpaper_search_debounce_flags_custom_font_and_meta() {
    let srv = MockServer::start().await;
    let relay = format!("{}/relay", srv.base);
    let desktop = FakeDesktop::new(None);
    let f = common::start_custom(
        |dir| seed_thumb(dir, "https://th.wallhaven.cc/small/wh-1.jpg"),
        move |s| {
            s.images_upstream = relay;
            s.wallpaper = WallpaperConfig::custom(Box::new(desktop));
        },
    )
    .await;
    let c = f.login().await;
    let app = f.host.app().clone();
    let store = app.store().clone();

    let meta = wait_slice(&f, UI_APPEARANCE_META_KEY, "meta", |v| {
        v["fonts"].as_array().is_some_and(|a| a.len() == 10)
    })
    .await;
    for font in meta["fonts"].as_array().unwrap() {
        assert!(font["family"].as_str().unwrap().contains("sans-serif"));
    }
    assert_eq!(meta["mini_player_opacity"]["min"], json!(0.0));
    assert_eq!(meta["mini_player_opacity"]["step"], json!(0.01));
    assert_eq!(meta["mini_player_opacity"]["default"], json!(0.55));
    assert_eq!(meta["deck_cover_opacity"]["default"], json!(1.0));
    assert_eq!(meta["ui_scale_default"], json!(100));
    assert_eq!(meta["font_name_max"], json!(64));
    assert_eq!(meta["catalog_search_from"], json!(12));

    f.rpc(&c, ACT, json!({ "kind": "set_open", "open": true }))
        .await;
    wait_slice(&f, WS_KEY, "init", |v| {
        v["open"] == true && v["status"] == "ready" && v["items"].as_array().unwrap().len() == 1
    })
    .await;
    let h0 = srv.search_hits.load(Ordering::SeqCst);
    assert_eq!(h0, 1);

    for q in ["n", "ne", "neo", "neon"] {
        f.rpc(&c, ACT, json!({ "kind": "set_query", "query": q }))
            .await;
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let hits = srv.search_hits.clone();
    let st = store.clone();
    eventually("debounced", move || {
        let ok = hits.load(Ordering::SeqCst) == h0 + 1
            && st
                .get(WS_KEY)
                .is_some_and(|v| v.value["query"] == "neon" && v.value["status"] == "ready");
        async move { ok }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(120)).await;
    assert_eq!(srv.search_hits.load(Ordering::SeqCst), h0 + 1);

    f.rpc(&c, ACT, json!({ "kind": "toggle_adult" })).await;
    let av = wait_slice(&f, WS_KEY, "adult", |v| {
        v["adult"] == true
            && v["adult_needs_key"] == true
            && v["adult_live"] == false
            && v["status"] == "ready"
    })
    .await;
    assert_eq!(av["caps"]["adult_needs_key"], true);

    let h1 = srv.search_hits.load(Ordering::SeqCst);
    f.rpc(&c, "wallpaper.set_api_key", json!({ "api_key": "k-123" }))
        .await;
    let hits = srv.search_hits.clone();
    let st = store.clone();
    eventually("key re-search", move || {
        let ok = hits.load(Ordering::SeqCst) > h1
            && st.get(WS_KEY).is_some_and(|v| {
                v.value["key_set"] == true
                    && v.value["adult_needs_key"] == false
                    && v.value["adult_live"] == true
                    && v.value["status"] == "ready"
            })
            && st
                .get(scd_wallpaper::CURRENT_SEARCH_KEY)
                .is_some_and(|v| v.value["status"] == "ready" && v.value["adult_active"] == true);
        async move { ok }
    })
    .await;

    f.rpc(&c, ACT, json!({ "kind": "load_more" })).await;
    wait_slice(&f, WS_KEY, "page 2", |v| {
        v["items"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;

    let fn_arg = json!({ "name": "  \"JetBrains\"; Mono  " });
    f.rpc(&c, "ui.appearance_set_custom_font_name", fn_arg)
        .await;
    wait_slice(&f, DESKTOP_KEY, "custom font", |v| {
        v["custom_font_name"] == "JetBrains Mono"
    })
    .await;

    f.host.set_surface("main", false);
    eventually("hidden", || {
        let app = app.clone();
        async move { !app.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(40)).await;
    let mut rx = store.bus().subscribe();
    f.rpc(&c, "wallpaper.set_api_key", json!({ "api_key": "" }))
        .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    while let Ok(msg) = rx.try_recv() {
        if let Change::Slice(s) = msg {
            assert_ne!(s.key.as_ref(), WS_KEY);
        }
    }

    f.host.set_surface("main", true);
    wait_slice(&f, WS_KEY, "show rebuild", |v| {
        v["key_set"] == false && v["adult_needs_key"] == true
    })
    .await;
}

fn answer(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or("");
    match (hit.method.as_str(), path) {
        ("GET", "/me") => Reply::json(200, common::USER),
        ("GET", p) if p.starts_with("/tracks/") && p.ends_with("/stream") => common::answer(hit),
        ("GET", "/audio/1") => common::answer(hit),
        _ => Reply::json(200, "{}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn overlay_escape_stack_closes_one_layer_at_a_time() {
    let api = Server::start(answer).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let srv = MockServer::start().await;
    let raw_base = srv.base.clone();
    let f = common::start_custom(common::legacy_files, move |s| {
        s.api = endpoints(&api_base, &api_base, &closed);
        s.bases = common::bases(&api_base);
        s.themes = ThemesConfig::system()
            .with_raw_base(raw_base)
            .with_background_sync(false);
    })
    .await;
    let c = f.login().await;

    f.rpc(&c, "themes.refresh", json!({ "manual": true })).await;
    wait_slice(&f, UI_APPEARANCE_THEMES_KEY, "themes", |v| {
        v["items"].as_array().is_some_and(|a| !a.is_empty())
    })
    .await;

    let tr = json!({
        "id": 77,
        "urn": "soundcloud:tracks:77",
        "title": "Nightcall",
        "duration": 240000,
        "user": { "id": 9, "urn": "soundcloud:users:9", "username": "Uploader" },
        "enrichment": { "primary_artist": { "id": "ar-7", "name": "Kavinsky" } }
    });
    f.rpc(&c, "player.play", json!({ "track": tr, "queue": [tr] }))
        .await;
    wait_slice(&f, UI_PLAYER_BLOCK_KEY, "targets", |v| {
        v["targets"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;

    f.rpc(&c, "ui.appearance_open_theme", json!({ "id": "bonbon" }))
        .await;
    f.rpc(&c, "ui.player_block_set_open", json!({ "open": true }))
        .await;
    f.rpc(&c, "ui.layout_menu_open", json!({ "scope": "player" }))
        .await;

    let lm = slice(&f, UI_LAYOUT_MENU_KEY);
    assert_eq!(lm["open"], true);
    assert_eq!(lm["scope"], "player");
    assert_eq!(lm["two_columns"], true);
    assert_eq!(lm["pristine"], true);
    assert_eq!(lm["reset_group"], "player");
    assert!(lm["entries"].as_array().unwrap().len() >= 8);
    assert_eq!(slice(&f, UI_PLAYER_BLOCK_KEY)["open"], true);
    assert_eq!(slice(&f, UI_APPEARANCE_THEMES_KEY)["open_id"], "bonbon");

    f.rpc(&c, "ui.close_overlay", json!(null)).await;
    assert_eq!(slice(&f, UI_LAYOUT_MENU_KEY)["open"], false);
    assert_eq!(slice(&f, UI_PLAYER_BLOCK_KEY)["open"], true);
    assert_eq!(slice(&f, UI_APPEARANCE_THEMES_KEY)["open_id"], "bonbon");

    f.rpc(&c, "ui.close_overlay", json!(null)).await;
    assert_eq!(slice(&f, UI_PLAYER_BLOCK_KEY)["open"], false);
    assert_eq!(slice(&f, UI_APPEARANCE_THEMES_KEY)["open_id"], "bonbon");

    f.rpc(&c, "ui.close_overlay", json!(null)).await;
    assert_eq!(slice(&f, UI_APPEARANCE_THEMES_KEY)["open_id"], Value::Null);

    f.rpc(&c, "ui.layout_menu_open", json!({ "scope": "player" }))
        .await;
    let tog = json!({ "scope": "player", "id": "like" });
    f.rpc(&c, "ui.appearance_layout_toggle", tog).await;
    wait_slice(&f, UI_LAYOUT_MENU_KEY, "dirty", |v| {
        v["open"] == true && v["pristine"] == false
    })
    .await;
    let rst = json!({ "group": "player" });
    f.rpc(&c, "ui.appearance_layout_reset_group", rst).await;
    assert_eq!(slice(&f, UI_LAYOUT_MENU_KEY)["open"], false);

    f.rpc(&c, "ui.layout_menu_open", json!({ "scope": "deck" }))
        .await;
    assert_eq!(slice(&f, UI_LAYOUT_MENU_KEY)["open"], true);
    f.rpc(&c, "ui.layout_menu_close", json!(null)).await;
    assert_eq!(slice(&f, UI_LAYOUT_MENU_KEY)["open"], false);
    drop(api);
}
