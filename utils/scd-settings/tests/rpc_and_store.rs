mod common;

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
    assert_eq!(value.as_object().unwrap().len(), 58);
    assert_eq!(value["accentColor"], "#ff5500");
    assert_eq!(value["bgPrimary"], "#08080a");
    assert_eq!(value["backgroundOpacity"], 0.15);
    assert_eq!(value["wallpaperRotationMinutes"], 15);
    assert_eq!(value["uiScale"], 100);
    assert_eq!(value["appIcon"], "ember");
    assert_eq!(value["miniPlayerOpacity"], Value::Null);
    assert_eq!(value["trackColumns"], json!({}));
    assert_eq!(value["liveBackground"], true);
    assert_eq!(value["customCssEnabled"], true);
    assert_eq!(value["discordRpcEnabled"], true);
    assert_eq!(value["obsPort"], 48555);
    assert_eq!(value["obsTemplate"], "{artist} - {title}");
    assert_eq!(value["globalHotkeys"]["playPause"], "Control+Alt+Space");
    assert_eq!(value["globalHotkeys"]["mute"], "");
    assert_eq!(value["layouts"]["deck"], json!([]));
    assert_eq!(value["homeStation"], "wave");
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
            "miniPlayerOpacity": 0.01,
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
    assert_eq!(next.mini_player_opacity, Some(0.1));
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
async fn theme_setters_follow_the_old_store() {
    let (_dir, app, _handle) = test_app();
    let next = call(
        &app,
        "settings.desktop_set_theme_preset",
        json!({"preset": "neon"}),
    )
    .await
    .unwrap();
    assert_eq!(next.accent_color, "#bf5af2");
    assert_eq!(next.bg_primary, "#08060f");
    let next = call(
        &app,
        "settings.desktop_set_accent_color",
        json!({"color": "#00FF00"}),
    )
    .await
    .unwrap();
    assert_eq!(next.accent_color, "#00ff00");
    assert_eq!(serde_json::to_value(next.theme_preset).unwrap(), "custom");
    let next = call(
        &app,
        "settings.desktop_set_theme_preset",
        json!({"preset": "dark"}),
    )
    .await
    .unwrap();
    assert_eq!(next.accent_color, "#ffffff");
    let next = call(
        &app,
        "settings.desktop_set_bg_primary",
        json!({"color": "#101010"}),
    )
    .await
    .unwrap();
    assert_eq!(next.bg_primary, "#101010");
    assert_eq!(serde_json::to_value(next.theme_preset).unwrap(), "custom");
    let err = call(
        &app,
        "settings.desktop_set_accent_color",
        json!({"color": "green"}),
    )
    .await
    .unwrap_err();
    assert!(err.contains("#rrggbb"), "{err}");

    let next = call(
        &app,
        "settings.desktop_set_perf_mode",
        json!({"mode": "light"}),
    )
    .await
    .unwrap();
    assert!(next.perf_mode_user_set);

    call(
        &app,
        "settings.desktop_patch",
        json!({"scheme": "white", "coverTint": true, "backgroundImage": "x.png", "sidebarCollapsed": true}),
    )
    .await
    .unwrap();
    let next = call(&app, "settings.desktop_reset_theme", Value::Null)
        .await
        .unwrap();
    assert_eq!(next.accent_color, "#ff5500");
    assert!(!next.cover_tint);
    assert_eq!(next.background_image, "");
    assert!(next.sidebar_collapsed);
    assert!(next.perf_mode_user_set);
}

#[tokio::test]
async fn sidebar_and_columns() {
    let (_dir, app, _handle) = test_app();
    let next = call(&app, "settings.desktop_toggle_sidebar", Value::Null)
        .await
        .unwrap();
    assert!(next.sidebar_collapsed);
    let next = call(&app, "settings.desktop_toggle_sidebar", Value::Null)
        .await
        .unwrap();
    assert!(!next.sidebar_collapsed);

    let next = call(
        &app,
        "settings.desktop_set_track_column",
        json!({"id": "size", "width": 99.6}),
    )
    .await
    .unwrap();
    assert_eq!(next.track_columns.size, Some(100));
    let next = call(
        &app,
        "settings.desktop_set_track_column",
        json!({"id": "size", "width": null}),
    )
    .await
    .unwrap();
    assert_eq!(next.track_columns.size, None);
}

fn playlist(urn: &str, title: &str) -> Value {
    json!({"urn": urn, "title": title, "artworkUrl": null})
}

fn artist(id: &str, name: &str) -> Value {
    json!({"id": id, "name": name, "avatarUrl": null, "path": format!("/a/{id}")})
}

#[tokio::test]
async fn pins_keep_the_old_order_rules() {
    let (_dir, app, _handle) = test_app();
    for (urn, title) in [("p1", "one"), ("p2", "two"), ("p3", "three")] {
        call(
            &app,
            "settings.desktop_pin_playlist",
            json!({"playlist": playlist(urn, title)}),
        )
        .await
        .unwrap();
    }
    let next = call(
        &app,
        "settings.desktop_pin_playlist",
        json!({"playlist": playlist("p1", "uno")}),
    )
    .await
    .unwrap();
    let urns: Vec<_> = next
        .pinned_playlists
        .iter()
        .map(|p| p.urn.as_str())
        .collect();
    assert_eq!(urns, ["p1", "p3", "p2"]);
    assert_eq!(next.pinned_playlists[0].title, "uno");

    let next = call(
        &app,
        "settings.desktop_rename_pinned_playlist",
        json!({"urn": "p2", "title": "dos"}),
    )
    .await
    .unwrap();
    assert_eq!(next.pinned_playlists[2].title, "dos");

    let next = call(
        &app,
        "settings.desktop_reorder_pinned_playlists",
        json!({"urns": ["p2", "p2", "zzz", "p1"]}),
    )
    .await
    .unwrap();
    let urns: Vec<_> = next
        .pinned_playlists
        .iter()
        .map(|p| p.urn.as_str())
        .collect();
    assert_eq!(urns, ["p2", "p1", "p3"]);

    let next = call(
        &app,
        "settings.desktop_unpin_playlist",
        json!({"urn": "p1"}),
    )
    .await
    .unwrap();
    assert_eq!(next.pinned_playlists.len(), 2);

    call(
        &app,
        "settings.desktop_pin_artist",
        json!({"artist": artist("a1", "A")}),
    )
    .await
    .unwrap();
    call(
        &app,
        "settings.desktop_pin_artist",
        json!({"artist": artist("a2", "B")}),
    )
    .await
    .unwrap();
    let next = call(
        &app,
        "settings.desktop_refresh_pinned_artist",
        json!({"artist": artist("a1", "A2")}),
    )
    .await
    .unwrap();
    assert_eq!(next.pinned_artists[0].name, "B");
    assert_eq!(next.pinned_artists[1].name, "A2");
    let next = call(
        &app,
        "settings.desktop_refresh_pinned_artist",
        json!({"artist": artist("a9", "X")}),
    )
    .await
    .unwrap();
    assert_eq!(next.pinned_artists.len(), 2);
    let next = call(&app, "settings.desktop_unpin_artist", json!({"id": "a2"}))
        .await
        .unwrap();
    assert_eq!(next.pinned_artists.len(), 1);
}

#[tokio::test]
async fn hotkeys_and_layouts() {
    let (_dir, app, _handle) = test_app();
    let next = call(
        &app,
        "settings.desktop_set_global_hotkey",
        json!({"action": "like", "accelerator": " Super+Shift+KeyL "}),
    )
    .await
    .unwrap();
    assert_eq!(next.global_hotkeys.like, "Shift+Super+KeyL");
    for bad in [
        "KeyL",
        "Control+M",
        "Control+KeyK",
        "Control+MediaPlayPause",
        "Control+Alt+Space",
        "Control+Alt+Unknown",
    ] {
        let err = call(
            &app,
            "settings.desktop_set_global_hotkey",
            json!({"action": "mute", "accelerator": bad}),
        )
        .await
        .unwrap_err();
        assert!(!err.is_empty(), "{bad} should fail");
    }
    let err = call(
        &app,
        "settings.desktop_patch",
        json!({"globalHotkeys": {"mute": "Control+Alt+Space"}}),
    )
    .await
    .unwrap_err();
    assert!(err.contains("playPause"), "{err}");
    let cleared = call(
        &app,
        "settings.desktop_set_global_hotkey",
        json!({"action": "like", "accelerator": "   "}),
    )
    .await
    .unwrap();
    assert_eq!(cleared.global_hotkeys.like, "");
    let next = call(&app, "settings.desktop_reset_global_hotkeys", Value::Null)
        .await
        .unwrap();
    assert_eq!(next.global_hotkeys.like, "");

    let next = call(
        &app,
        "settings.desktop_set_layout",
        json!({"scope": "quick", "entries": [
            {"id": "rest", "hidden": false},
            {"id": "likes", "hidden": true},
            {"id": "likes", "hidden": false},
            {"id": "ghost", "hidden": false},
            {"id": "history", "hidden": false, "zone": "left"}
        ]}),
    )
    .await
    .unwrap();
    let ids: Vec<_> = next.layouts.quick.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["likes", "history", "rest"]);
    assert!(next.layouts.quick[0].hidden);
    assert_eq!(next.layouts.quick[1].zone, None);

    let next = call(
        &app,
        "settings.desktop_set_layout",
        json!({"scope": "player", "entries": [
            {"id": "sound", "hidden": false, "zone": "title"},
            {"id": "queue", "hidden": false, "zone": "right"}
        ]}),
    )
    .await
    .unwrap();
    assert_eq!(next.layouts.player[0].zone, None);
    assert!(next.layouts.player[1].zone.is_some());
    let next = call(
        &app,
        "settings.desktop_set_layout",
        json!({"scope": "deck", "entries": [{"id": "more", "hidden": false, "zone": "title"}]}),
    )
    .await
    .unwrap();
    assert!(next.layouts.deck[0].zone.is_some());

    let next = call(
        &app,
        "settings.desktop_reset_layout",
        json!({"scope": "quick"}),
    )
    .await
    .unwrap();
    assert!(next.layouts.quick.is_empty());
    assert_eq!(next.layouts.player.len(), 2);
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
async fn wallhaven_key_stays_in_keychain_and_never_leaks_to_json_or_ui() {
    let dir = tempfile::tempdir().unwrap();
    let keychain = common::keychain_in(dir.path());
    let (app, handle) = common::app_in_with_keychain(dir.path(), &keychain);

    let raw = app
        .dispatch(
            "settings.desktop_patch",
            json!({"wallhavenApiKey": "  super-secret-wh  "}),
        )
        .await
        .unwrap();
    assert_eq!(raw["wallhavenApiKeySet"], true);
    assert!(raw.get("wallhavenApiKey").is_none());
    assert_eq!(
        handle.wallhaven_api_key().unwrap().unwrap().as_str(),
        "super-secret-wh"
    );

    handle.flush().await.unwrap();
    let on_disk =
        std::fs::read_to_string(dir.path().join("state").join("desktop-settings.json")).unwrap();
    assert!(!on_disk.contains("super-secret-wh"));
    assert!(!on_disk.contains("\"wallhavenApiKey\""));

    let err = call(
        &app,
        "settings.desktop_patch",
        json!({"wallhavenApiKeySet": false}),
    )
    .await
    .unwrap_err();
    assert!(err.contains("wallhavenApiKeySet"), "{err}");

    let err = call(
        &app,
        "settings.desktop_patch",
        json!({"wallhavenApiKey": "should-not-save", "obsPort": 80}),
    )
    .await
    .unwrap_err();
    assert!(err.contains("obsPort"), "{err}");
    assert_eq!(
        handle.wallhaven_api_key().unwrap().unwrap().as_str(),
        "super-secret-wh"
    );

    let cleared = call(
        &app,
        "settings.desktop_patch",
        json!({"wallhavenApiKey": "   "}),
    )
    .await
    .unwrap();
    assert!(!cleared.wallhaven_api_key_set);
    assert!(handle.wallhaven_api_key().unwrap().is_none());

    call(
        &app,
        "settings.desktop_patch",
        json!({"wallhavenApiKey": "again"}),
    )
    .await
    .unwrap();
    let after_other_reset = call(&app, "settings.desktop_reset", json!({"keys": ["uiScale"]}))
        .await
        .unwrap();
    assert!(after_other_reset.wallhaven_api_key_set);
    assert_eq!(
        handle.wallhaven_api_key().unwrap().unwrap().as_str(),
        "again"
    );

    let after_key_reset = call(
        &app,
        "settings.desktop_reset",
        json!({"keys": ["wallhavenApiKey"]}),
    )
    .await
    .unwrap();
    assert!(!after_key_reset.wallhaven_api_key_set);
    assert!(handle.wallhaven_api_key().unwrap().is_none());
}

struct DeniedVault;

impl scd_keychain::Vault for DeniedVault {
    fn load(
        &self,
        _name: &str,
    ) -> scd_keychain::ChatResult<Option<scd_keychain::Zeroizing<Vec<u8>>>> {
        Err(scd_keychain::ChatError::KeychainDenied)
    }

    fn save(&self, _name: &str, _secret: &[u8]) -> scd_keychain::ChatResult<()> {
        Err(scd_keychain::ChatError::KeychainDenied)
    }

    fn delete(&self, _name: &str) -> scd_keychain::ChatResult<()> {
        Err(scd_keychain::ChatError::KeychainDenied)
    }
}

#[tokio::test]
async fn wallhaven_patch_reports_keychain_denial_without_mutating_settings() {
    let dir = tempfile::tempdir().unwrap();
    let keychain = common::keychain_with(dir.path(), Box::new(DeniedVault));
    let (app, handle) = common::app_in_with_keychain(dir.path(), &keychain);

    let err = app
        .dispatch(
            "settings.desktop_patch",
            json!({"uiScale": 120, "wallhavenApiKey": "secret"}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code, "keychain_denied");
    assert_eq!(handle.get().ui_scale, 100);
    assert!(!handle.get().wallhaven_api_key_set);
}
