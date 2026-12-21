use crate::common;

use scd_settings::DesktopSettings;
use serde_json::{Value, json};

use common::test_app;

async fn call(app: &sc_app::App, method: &str, args: Value) -> Result<DesktopSettings, String> {
    match app.dispatch(method, args).await {
        Ok(value) => Ok(serde_json::from_value(value).unwrap()),
        Err(err) => Err(err.message),
    }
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
        json!({"global_hotkeys": {"mute": "Control+Alt+Space"}}),
    )
    .await
    .unwrap_err();
    assert!(err.contains("play_pause"), "{err}");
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
async fn wallhaven_key_stays_in_keychain_and_never_leaks_to_json_or_ui() {
    let dir = tempfile::tempdir().unwrap();
    let keychain = common::keychain_in(dir.path());
    let (app, handle) = common::app_in_with_keychain(dir.path(), &keychain);

    let raw = app
        .dispatch(
            "settings.desktop_patch",
            json!({"wallhaven_api_key": "  super-secret-wh  "}),
        )
        .await
        .unwrap();
    assert_eq!(raw["wallhaven_api_key_set"], true);
    assert!(raw.get("wallhaven_api_key").is_none());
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
        json!({"wallhaven_api_key_set": false}),
    )
    .await
    .unwrap_err();
    assert!(err.contains("wallhaven_api_key_set"), "{err}");

    let err = call(
        &app,
        "settings.desktop_patch",
        json!({"wallhaven_api_key": "should-not-save", "obs_port": 80}),
    )
    .await
    .unwrap_err();
    assert!(err.contains("obs_port"), "{err}");
    assert_eq!(
        handle.wallhaven_api_key().unwrap().unwrap().as_str(),
        "super-secret-wh"
    );

    let cleared = call(
        &app,
        "settings.desktop_patch",
        json!({"wallhaven_api_key": "   "}),
    )
    .await
    .unwrap();
    assert!(!cleared.wallhaven_api_key_set);
    assert!(handle.wallhaven_api_key().unwrap().is_none());

    call(
        &app,
        "settings.desktop_patch",
        json!({"wallhaven_api_key": "again"}),
    )
    .await
    .unwrap();
    let after_other_reset = call(
        &app,
        "settings.desktop_reset",
        json!({"keys": ["ui_scale"]}),
    )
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
        json!({"keys": ["wallhaven_api_key"]}),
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
            json!({"ui_scale": 120, "wallhaven_api_key": "secret"}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code, "keychain_denied");
    assert_eq!(handle.get().ui_scale, 100);
    assert!(!handle.get().wallhaven_api_key_set);
}
