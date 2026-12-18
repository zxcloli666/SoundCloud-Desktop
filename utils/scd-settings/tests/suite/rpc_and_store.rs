use crate::common;

use scd_settings::DesktopSettings;
use serde_json::{Value, json};

use common::{app_in, test_app};

async fn call(app: &sc_app::App, method: &str, args: Value) -> Result<DesktopSettings, String> {
    match app.dispatch(method, args).await {
        Ok(value) => Ok(serde_json::from_value(value).unwrap()),
        Err(err) => Err(err.message),
    }
}

#[tokio::test]
async fn defaults_match_the_old_store() {
    let (_dir, _app, handle) = test_app();
    let value = serde_json::to_value(handle.get()).unwrap();
    assert_eq!(value.as_object().unwrap().len(), 61);
    assert_eq!(value["shareListeningActivity"], true);
    assert_eq!(value["playerSeekStyle"], "waveform");
    assert_eq!(value["accentColor"], "#ff5500");
    assert_eq!(value["bgPrimary"], "#08080a");
    assert_eq!(value["backgroundOpacity"], 0.15);
    assert_eq!(value["wallpaperRotationMinutes"], 15);
    assert_eq!(value["uiScale"], 100);
    assert_eq!(value["miniPlayerOpacity"], Value::Null);
    assert_eq!(value["miniPlayerMode"], "normal");
    assert_eq!(value["miniPlayerGameLook"], "compact");
    assert_eq!(value["miniPlayerGameAnimations"], false);
    assert_eq!(value["trackColumns"], json!({}));
    assert_eq!(value["liveBackground"], true);
    assert_eq!(value["customCssEnabled"], true);
    assert_eq!(value["discordRpcEnabled"], true);
    assert_eq!(value["obsPort"], 48555);
    assert_eq!(value["obsTemplate"], "{artist} - {title}");
    assert_eq!(value["globalHotkeys"]["playPause"], "Control+Alt+Space");
    assert_eq!(
        value["globalHotkeys"]["miniPlayerToggle"],
        "Control+Alt+Shift+KeyM"
    );
    assert_eq!(
        value["globalHotkeys"]["miniPlayerMode"],
        "Control+Alt+Shift+KeyG"
    );
    assert_eq!(
        value["globalHotkeys"]["miniPlayerClickThrough"],
        scd_hotkeys::DEFAULT_MINI_PLAYER_CLICK_THROUGH
    );
    assert_eq!(value["globalHotkeys"]["mute"], "");
    assert_eq!(value["layouts"]["deck"], json!([]));
    assert_eq!(value["deckCoverOpacity"], 1.0);
}

#[tokio::test]
async fn patch_validates_clamps_and_updates_slice() {
    let (_dir, app, handle) = test_app();
    let next = call(
        &app,
        "settings.desktop_patch",
        json!({
            "accentColor": " #AABBCC ",
            "bgPrimary": "red",
            "backgroundOpacity": 2,
            "backgroundDim": 0.9,
            "backgroundBlur": 99,
            "wallpaperRotationNames": [" a.jpg ", "a.jpg", "", "b.jpg"],
            "wallpaperRotationMinutes": 7,
            "uiScale": 94,
            "miniPlayerOpacity": -0.2,
            "deckCoverOpacity": -1,
            "wallhavenApiKey": "  key ",
            "customFontName": "  My \"Font\"  (x) ",
            "trackColumns": {"plays": 10, "time": 500},
            "globalHotkeys": {"mute": " Control+KeyM "}
        }),
    )
    .await
    .unwrap();
    assert_eq!(next.accent_color, "#aabbcc");
    assert_eq!(next.bg_primary, "#08080a");
    assert_eq!(next.background_opacity, 0.7);
    assert_eq!(next.background_dim, 0.85);
    assert_eq!(next.background_blur, 40);
    assert_eq!(next.wallpaper_rotation_names, ["a.jpg", "b.jpg"]);
    assert_eq!(next.wallpaper_rotation_minutes, 15);
    assert_eq!(next.ui_scale, 90);
    assert_eq!(next.mini_player_opacity, Some(0.0));
    assert_eq!(next.deck_cover_opacity, 0.0);
    assert!(next.wallhaven_api_key_set);
    assert_eq!(handle.wallhaven_api_key().unwrap().unwrap().as_str(), "key");
    assert_eq!(next.custom_font_name, "My Font x");
    assert_eq!(next.track_columns.plays, Some(40));
    assert_eq!(next.track_columns.time, Some(160));
    assert_eq!(next.track_columns.likes, None);
    assert_eq!(next.global_hotkeys.mute, "Control+KeyM");
    assert_eq!(next.global_hotkeys.play_pause, "Control+Alt+Space");
    assert_eq!(handle.get(), next);
    assert_eq!(handle.slice().get(), next);
}

#[tokio::test]
async fn patch_is_raw_and_refuses_bad_input() {
    let (_dir, app, _handle) = test_app();
    let next = call(
        &app,
        "settings.desktop_patch",
        json!({"accentColor": "#112233", "perfMode": "light"}),
    )
    .await
    .unwrap();
    assert_eq!(next.accent_color, "#112233");
    assert_eq!(
        serde_json::to_value(next.theme_preset).unwrap(),
        "soundcloud"
    );
    assert!(!next.perf_mode_user_set);

    let err = call(&app, "settings.desktop_patch", json!({"bogus": 1}))
        .await
        .unwrap_err();
    assert!(err.contains("unknown setting bogus"), "{err}");
    let err = call(
        &app,
        "settings.desktop_patch",
        json!({"startupPage": "nowhere"}),
    )
    .await
    .unwrap_err();
    assert!(err.contains("unknown variant"), "{err}");
    let err = call(&app, "settings.desktop_patch", json!({"obsPort": 80}))
        .await
        .unwrap_err();
    assert!(err.contains("obsPort"), "{err}");
    let err = call(&app, "settings.desktop_patch", json!({"obsPort": 70000}))
        .await
        .unwrap_err();
    assert!(!err.is_empty());
    let kept = call(&app, "settings.desktop_patch", json!({"obsPort": 4000}))
        .await
        .unwrap();
    assert_eq!(kept.obs_port, 4000);
}

#[tokio::test]
async fn reset_all_and_by_key() {
    let (_dir, app, _handle) = test_app();
    call(
        &app,
        "settings.desktop_patch",
        json!({"uiScale": 120, "obsPort": 5000, "customCss": "a{}"}),
    )
    .await
    .unwrap();
    let some = call(
        &app,
        "settings.desktop_reset",
        json!({"keys": ["uiScale", "customCss"]}),
    )
    .await
    .unwrap();
    assert_eq!(some.ui_scale, 100);
    assert_eq!(some.custom_css, "");
    assert_eq!(some.obs_port, 5000);
    let err = call(&app, "settings.desktop_reset", json!({"keys": ["nope"]}))
        .await
        .unwrap_err();
    assert!(err.contains("unknown setting nope"), "{err}");
    let all = call(&app, "settings.desktop_reset", Value::Null)
        .await
        .unwrap();
    assert_eq!(all, DesktopSettings::default());
}

#[tokio::test]
async fn doc_survives_restart() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (app, handle) = app_in(dir.path());
        call(
            &app,
            "settings.desktop_patch",
            json!({"uiScale": 120, "obsPort": 4321}),
        )
        .await
        .unwrap();
        handle.flush().await.unwrap();
    }
    let (_app, handle) = app_in(dir.path());
    let loaded = handle.get();
    assert_eq!(loaded.ui_scale, 120);
    assert_eq!(loaded.obs_port, 4321);
    assert!(
        dir.path()
            .join("state")
            .join("desktop-settings.json")
            .exists()
    );
}

#[tokio::test]
async fn startup_page_accepts_all_valid_routes_and_persists() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (app, handle) = app_in(dir.path());
        assert_eq!(
            serde_json::to_value(handle.get().startup_page).unwrap(),
            "home"
        );
        for expected in ["search", "library", "settings", "home", "library"] {
            let next = call(
                &app,
                "settings.desktop_patch",
                json!({ "startupPage": expected }),
            )
            .await
            .unwrap();
            assert_eq!(serde_json::to_value(next.startup_page).unwrap(), expected);
            assert_eq!(
                serde_json::to_value(handle.slice().get().startup_page).unwrap(),
                expected
            );
        }
        handle.flush().await.unwrap();
    }
    let (_app, handle) = app_in(dir.path());
    assert_eq!(
        serde_json::to_value(handle.get().startup_page).unwrap(),
        "library"
    );
}

#[tokio::test]
async fn home_aside_switches_to_wave_and_persists() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (app, handle) = app_in(dir.path());
        assert_eq!(
            serde_json::to_value(handle.get().home_aside).unwrap(),
            "next"
        );
        let next = call(
            &app,
            "settings.desktop_patch",
            json!({ "homeAside": "wave" }),
        )
        .await
        .unwrap();
        assert_eq!(serde_json::to_value(next.home_aside).unwrap(), "wave");
        assert_eq!(
            serde_json::to_value(handle.slice().get().home_aside).unwrap(),
            "wave"
        );
        handle.flush().await.unwrap();
    }
    let (_app, handle) = app_in(dir.path());
    assert_eq!(
        serde_json::to_value(handle.get().home_aside).unwrap(),
        "wave"
    );
}
