use crate::common;

use common::eventually;
use scd_themes::{CUSTOM_CSS_KEY, LOOK_KEY};
use scd_wallpaper::STATE_KEY as WALLPAPER_STATE_KEY;
use serde_json::{Value, json};

async fn wait_slice(
    fixture: &common::Fixture,
    label: &str,
    key: &'static str,
    pred: impl Fn(&Value) -> bool + Copy,
) -> Value {
    eventually(label, || {
        let store = fixture.host.app().store().clone();
        async move { store.get(key).is_some_and(|v| pred(&v.value)) }
    })
    .await;
    (*fixture.host.app().store().get(key).unwrap().value).clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn accent_bg_preset_font_and_custom_css_enabled_propagate_to_themes_slices() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;

    fixture
        .rpc(
            &cookie,
            "settings.desktop_set_accent_color",
            json!({ "color": "#22aa88" }),
        )
        .await;
    let look = wait_slice(&fixture, "accent propagates to look", LOOK_KEY, |v| {
        v["accent"] == "#22aa88"
    })
    .await;
    assert_eq!(look["vars"]["--color-accent"], "#22aa88");
    assert_eq!(look["vars"]["--accent-rgb"], "34 170 136");

    fixture
        .rpc(
            &cookie,
            "settings.desktop_set_bg_primary",
            json!({ "color": "#10141c" }),
        )
        .await;
    let look = wait_slice(&fixture, "bgPrimary propagates to look", LOOK_KEY, |v| {
        v["bg"] == "#10141c"
    })
    .await;
    assert_eq!(look["vars"]["--bg-primary"], "#10141c");
    assert!(
        look["vars"]["--bg-titlebar"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
    );
    let custom_titlebar = look["vars"]["--bg-titlebar"].as_str().unwrap().to_owned();

    fixture
        .rpc(
            &cookie,
            "settings.desktop_set_theme_preset",
            json!({ "preset": "forest" }),
        )
        .await;
    let look = wait_slice(&fixture, "themePreset forest applied", LOOK_KEY, |v| {
        v["accent"] == "#22c55e" && v["bg"] == "#050e08"
    })
    .await;
    assert_eq!(look["vars"]["--color-accent"], "#22c55e");
    assert_eq!(look["vars"]["--accent-rgb"], "34 197 94");
    assert_eq!(look["vars"]["--bg-primary"], "#050e08");
    assert_ne!(look["vars"]["--bg-titlebar"], custom_titlebar);
    assert_eq!(
        fixture
            .host
            .app()
            .store()
            .get(scd_settings::SLICE_KEY)
            .unwrap()
            .value["theme_preset"],
        "forest"
    );

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "interface_font": "rubik" }),
        )
        .await;
    let look = wait_slice(&fixture, "built-in font rubik applied", LOOK_KEY, |v| {
        v["vars"]["--font-sans"]
            .as_str()
            .is_some_and(|s| s.contains("Rubik"))
    })
    .await;
    assert!(
        look["vars"]["--font-sans"]
            .as_str()
            .unwrap()
            .contains("Rubik")
    );

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({
                "custom_css": "[data-ui=\"sidebar\"] { opacity: 0.85; }",
                "custom_css_enabled": true
            }),
        )
        .await;
    wait_slice(&fixture, "custom css enabled", CUSTOM_CSS_KEY, |v| {
        v["enabled"] == true
            && v["css"]
                .as_str()
                .is_some_and(|s| s.contains("opacity: 0.85"))
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "custom_css_enabled": false }),
        )
        .await;
    let disabled = wait_slice(&fixture, "custom css disabled", CUSTOM_CSS_KEY, |v| {
        v["enabled"] == false
    })
    .await;
    assert_eq!(disabled["css"], "");
    assert_eq!(disabled["suppressed"], false);
    assert!(!fixture.host.themes().custom_css().enabled);
    assert!(fixture.host.themes().custom_css().css.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn background_dim_propagates_to_wallpaper_state_slice() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;

    let initial = fixture
        .host
        .app()
        .store()
        .get(WALLPAPER_STATE_KEY)
        .unwrap()
        .value;
    assert_eq!(initial["dim"], 0.0);

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "background_dim": 0.45 }),
        )
        .await;
    let updated = wait_slice(
        &fixture,
        "wallpaper dim reflects 0.45",
        WALLPAPER_STATE_KEY,
        |v| v["dim"].as_f64().is_some_and(|d| (d - 0.45).abs() < 1e-6),
    )
    .await;
    assert!((updated["dim"].as_f64().unwrap() - 0.45).abs() < 1e-6);

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "background_dim": 0.95 }),
        )
        .await;
    wait_slice(
        &fixture,
        "wallpaper dim reflects clamped 0.85",
        WALLPAPER_STATE_KEY,
        |v| v["dim"].as_f64().is_some_and(|d| (d - 0.85).abs() < 1e-6),
    )
    .await;
}
