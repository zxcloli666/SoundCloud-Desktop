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
    assert_eq!(value.as_object().unwrap().len(), 77);
    assert_eq!(value["keep_webview"], false);
    assert_eq!(value["tray_left_click"], "mini_player");
    assert_eq!(value["disable_local_hotkeys"], false);
    assert_eq!(value["local_hotkeys"], json!({}));
    assert_eq!(value["volume_boost_200"], false);
    assert_eq!(value["playlist_folders"], json!([]));
    assert_eq!(value["mini_player_karaoke"], false);
    assert_eq!(value["hide_click_through_border"], false);
    assert_eq!(value["show_stars_background"], true);
    assert_eq!(value["hide_flowdeck_sides"], false);
    assert_eq!(value["queue_panel_pinned"], false);
    assert_eq!(value["lyrics_visualizer_style"], "bars");
    assert_eq!(value["search_tiles_always_show_labels"], true);
    assert_eq!(value["skipped_update_version"], Value::Null);
    assert_eq!(value["global_hotkeys"]["equalizer"], "");
    assert_eq!(value["lyrics_local_autosync"], true);
    assert_eq!(value["auto_download_likes"], false);
    assert_eq!(value["share_listening_activity"], true);
    assert_eq!(value["player_seek_style"], "waveform");
    assert_eq!(value["accent_color"], "#ff5500");
    assert_eq!(value["bg_primary"], "#08080a");
    assert_eq!(value["background_opacity"], 0.15);
    assert_eq!(value["wallpaper_rotation_minutes"], 15);
    assert_eq!(value["ui_scale"], 100);
    assert_eq!(value["mini_player_opacity"], Value::Null);
    assert_eq!(value["mini_player_mode"], "normal");
    assert_eq!(value["mini_player_game_look"], "compact");
    assert_eq!(value["mini_player_game_animations"], false);
    assert_eq!(value["track_columns"], json!({}));
    assert_eq!(value["live_background"], true);
    assert_eq!(value["custom_css_enabled"], true);
    assert_eq!(value["discord_rpc_enabled"], true);
    assert_eq!(value["obs_port"], 48555);
    assert_eq!(value["obs_template"], "{artist} - {title}");
    assert_eq!(value["global_hotkeys"]["play_pause"], "Control+Alt+Space");
    assert_eq!(
        value["global_hotkeys"]["mini_player_toggle"],
        "Control+Alt+Shift+KeyM"
    );
    assert_eq!(
        value["global_hotkeys"]["mini_player_mode"],
        "Control+Alt+Shift+KeyG"
    );
    assert_eq!(
        value["global_hotkeys"]["mini_player_click_through"],
        scd_hotkeys::DEFAULT_MINI_PLAYER_CLICK_THROUGH
    );
    assert_eq!(value["global_hotkeys"]["mute"], "");
    assert_eq!(value["layouts"]["deck"], json!([]));
    assert_eq!(value["deck_cover_opacity"], 1.0);
}

#[tokio::test]
async fn patch_validates_clamps_and_updates_slice() {
    let (_dir, app, handle) = test_app();
    let next = call(
        &app,
        "settings.desktop_patch",
        json!({
            "accent_color": " #AABBCC ",
            "bg_primary": "red",
            "background_opacity": 2,
            "background_dim": 0.9,
            "background_blur": 99,
            "wallpaper_rotation_names": [" a.jpg ", "a.jpg", "", "b.jpg"],
            "wallpaper_rotation_minutes": 7,
            "ui_scale": 94,
            "mini_player_opacity": -0.2,
            "deck_cover_opacity": -1,
            "wallhaven_api_key": "  key ",
            "custom_font_name": "  My \"Font\"  (x) ",
            "track_columns": {"plays": 10, "time": 500},
            "global_hotkeys": {"mute": " Control+KeyM "}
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
        json!({"accent_color": "#112233", "perf_mode": "light"}),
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
        json!({"startup_page": "nowhere"}),
    )
    .await
    .unwrap_err();
    assert!(err.contains("unknown variant"), "{err}");
    let err = call(&app, "settings.desktop_patch", json!({"obs_port": 80}))
        .await
        .unwrap_err();
    assert!(err.contains("obs_port"), "{err}");
    let err = call(&app, "settings.desktop_patch", json!({"obs_port": 70000}))
        .await
        .unwrap_err();
    assert!(!err.is_empty());
    let kept = call(&app, "settings.desktop_patch", json!({"obs_port": 4000}))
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
        json!({"ui_scale": 120, "obs_port": 5000, "custom_css": "a{}"}),
    )
    .await
    .unwrap();
    let some = call(
        &app,
        "settings.desktop_reset",
        json!({"keys": ["ui_scale", "custom_css"]}),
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
            json!({"ui_scale": 120, "obs_port": 4321}),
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
                json!({ "startup_page": expected }),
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
            json!({ "home_aside": "wave" }),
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
