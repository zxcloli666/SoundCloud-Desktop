use crate::common;

use std::time::Duration;

use common::eventually;
use sc_api::testing::{Reply, Server, endpoints};
use sc_app::Change;
use scd_host::{
    UI_PERF_KEY, UI_SCENE_AMBIENT_KEY, UI_SCENE_DECK_KEY, UI_SCENE_GLOW_KEY, UI_SCENE_MOMENTS_KEY,
    perf_from,
};
use scd_settings::PerfMode;
use serde_json::{Value, json};

async fn wait_slice(
    fixture: &common::Fixture,
    key: &'static str,
    label: &str,
    pred: impl Fn(&Value) -> bool + Send + Sync + 'static,
) -> Value {
    let store = fixture.host.app().store().clone();
    eventually(label, move || {
        let store = store.clone();
        let ok = store.get(key).is_some_and(|v| pred(&v.value));
        async move { ok }
    })
    .await;
    (*fixture.host.app().store().get(key).unwrap().value).clone()
}

#[test]
fn perf_from_rules_cover_all_modes_and_software() {
    let beauty = perf_from(PerfMode::Beauty, false);
    assert!(!beauty.light && beauty.glow);
    assert_eq!(beauty.blur_scale, 1.0);
    assert_eq!(beauty.crate_max_layers, 5);
    assert_eq!(beauty.auth_star_ratio, 1.0);
    assert_eq!(beauty.tray_stock_opacity, 0.55);

    let medium = perf_from(PerfMode::Medium, false);
    assert!(!medium.light && !medium.glow);
    assert_eq!(medium.blur_scale, 0.5);
    assert_eq!(medium.crate_max_layers, 3);
    assert_eq!(medium.auth_star_ratio, 0.5);
    assert_eq!(medium.tray_stock_opacity, 0.55);

    let light = perf_from(PerfMode::Light, false);
    assert!(light.light && !light.glow);
    assert_eq!(light.blur_scale, 0.0);
    assert_eq!(light.crate_max_layers, 1);
    assert_eq!(light.auth_star_ratio, 0.0);
    assert_eq!(light.tray_stock_opacity, 0.92);

    let sw = perf_from(PerfMode::Beauty, true);
    assert!(sw.software && sw.light && !sw.glow);
    assert_eq!(sw.blur_scale, 0.0);
    assert_eq!(sw.crate_max_layers, 1);
    assert_eq!(sw.auth_star_ratio, 0.0);
    assert_eq!(sw.tray_stock_opacity, 0.92);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ui_perf_and_scene_slices_react_and_respect_hidden_drawing() {
    let api = Server::start(|hit| {
        let path = hit.path.split('?').next().unwrap_or(&hit.path);
        match (hit.method.as_str(), path) {
            ("GET", "/me") => Reply::json(200, common::USER),
            ("GET", p) if p.starts_with("/tracks/") && p.ends_with("/stream") => {
                common::answer(hit)
            }
            ("GET", "/audio/1") => common::answer(hit),
            _ => Reply::json(200, "{}"),
        }
    })
    .await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;
    let app = fixture.host.app().clone();
    let store = app.store().clone();

    fixture
        .rpc(
            &cookie,
            "settings.desktop_set_perf_mode",
            json!({ "mode": "beauty" }),
        )
        .await;
    let perf_b = wait_slice(&fixture, UI_PERF_KEY, "perf beauty", |v| {
        v["perf_mode"] == "beauty" && v["crate_max_layers"] == 5
    })
    .await;
    assert_eq!(perf_b["glow"], true);
    assert_eq!(perf_b["tray_stock_opacity"], 0.55);

    fixture
        .rpc(
            &cookie,
            "settings.desktop_set_perf_mode",
            json!({ "mode": "medium" }),
        )
        .await;
    let perf_m = wait_slice(&fixture, UI_PERF_KEY, "perf medium", |v| {
        v["perf_mode"] == "medium" && v["crate_max_layers"] == 3
    })
    .await;
    assert_eq!(perf_m["blur_scale"], 0.5);
    assert_eq!(perf_m["auth_star_ratio"], 0.5);

    let glow_default = wait_slice(&fixture, UI_SCENE_GLOW_KEY, "glow default calm", |v| {
        v["live"] == true && v["animate"] == true && v["drift"] == true && v["cover_tint"] == false
    })
    .await;
    assert!(
        glow_default["a"]
            .as_str()
            .is_some_and(|s| s.starts_with("rgb(")),
        "calm accent glow should derive tinted rgb orb colors"
    );

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "cover_tint": true }),
        )
        .await;
    let glow_m = wait_slice(&fixture, UI_SCENE_GLOW_KEY, "glow cover tint on", |v| {
        v["live"] == false && v["cover_tint"] == true && v["animate"] == true && v["drift"] == true
    })
    .await;
    assert_eq!(glow_m["cover_tint"], true);

    fixture
        .rpc(
            &cookie,
            "settings.desktop_set_perf_mode",
            json!({ "mode": "beauty" }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "live_background": false }),
        )
        .await;
    wait_slice(&fixture, UI_SCENE_MOMENTS_KEY, "moments live off", |v| {
        v["live"] == true && v["animate"] == false
    })
    .await;
    wait_slice(&fixture, UI_SCENE_AMBIENT_KEY, "ambient live off", |v| {
        v["live"] == false
    })
    .await;

    fixture.host.set_surface("main", false);
    eventually("hidden", || {
        let a = app.clone();
        async move { !a.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(40)).await;

    let mut rx = store.bus().subscribe();
    let collect = |rx: &mut tokio::sync::broadcast::Receiver<Change>| -> Vec<String> {
        let mut keys = Vec::new();
        while let Ok(msg) = rx.try_recv() {
            if let Change::Slice(s) = msg
                && matches!(
                    s.key.as_ref(),
                    UI_PERF_KEY
                        | UI_SCENE_DECK_KEY
                        | UI_SCENE_GLOW_KEY
                        | UI_SCENE_AMBIENT_KEY
                        | UI_SCENE_MOMENTS_KEY
                )
            {
                keys.push(s.key.as_ref().to_owned());
            }
        }
        keys
    };

    fixture
        .rpc(
            &cookie,
            "settings.desktop_set_perf_mode",
            json!({ "mode": "light" }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "live_background": true }),
        )
        .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    assert!(collect(&mut rx).is_empty());

    fixture.host.set_surface("main", true);
    let perf_l = wait_slice(&fixture, UI_PERF_KEY, "perf light on show", |v| {
        v["perf_mode"] == "light" && v["light"] == true && v["tray_stock_opacity"] == 0.92
    })
    .await;
    assert_eq!(perf_l["crate_max_layers"], 1);
    wait_slice(
        &fixture,
        UI_SCENE_MOMENTS_KEY,
        "moments light on show",
        |v| v["live"] == false && v["animate"] == false,
    )
    .await;
    let deck_l = wait_slice(&fixture, UI_SCENE_DECK_KEY, "deck light on show", |v| {
        v["live"] == false && v["animate"] == false
    })
    .await;
    assert_eq!(deck_l["motion"]["bass_bins"], 8);
    assert_eq!(deck_l["motion"]["scroll_settle_ms"], 110);
    assert_eq!(deck_l["motion"]["speeds_up"][1], 24.0);
    assert_eq!(deck_l["motion"]["speeds_down"][1], 88.0);
}
