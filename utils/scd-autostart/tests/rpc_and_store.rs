mod common;

use scd_autostart::{AutostartState, LOGIN_ARG, SLICE_KEY};
use serde_json::{Value, json};

use common::{app_in, test_app};

async fn call(app: &sc_app::App, method: &str, args: Value) -> Result<AutostartState, String> {
    match app.dispatch(method, args).await {
        Ok(value) => Ok(serde_json::from_value(value).unwrap()),
        Err(err) => Err(err.message),
    }
}

#[tokio::test]
async fn defaults_and_slice_use_snake_case() {
    let (_dir, app, handle) = test_app();
    let raw = app.dispatch("autostart.get", Value::Null).await.unwrap();
    assert_eq!(raw["enabled"], false);
    assert_eq!(raw["start_minimized"], false);
    assert_eq!(raw["tray_available"], false);
    let shown = handle.set_tray_available(true);
    assert!(shown.start_minimized);
    let raw = app.dispatch("autostart.get", Value::Null).await.unwrap();

    let state: AutostartState = serde_json::from_value(raw).unwrap();
    assert_eq!(handle.slice().get(), state);
    assert_eq!(SLICE_KEY, "autostart.state");
}

#[tokio::test]
async fn set_minimized_round_trips_and_persists() {
    let (dir, app, handle) = test_app();
    let next = call(
        &app,
        "autostart.set_minimized",
        json!({ "startMinimized": false }),
    )
    .await
    .unwrap();
    assert!(!next.start_minimized);
    assert_eq!(handle.slice().get(), next);
    handle.flush().await.unwrap();

    let (reopened, reopened_handle) = app_in(dir.path(), None);
    let loaded = call(&reopened, "autostart.get", Value::Null).await.unwrap();
    assert!(!loaded.start_minimized);
    assert_eq!(reopened_handle.slice().get(), loaded);
}

#[tokio::test]
async fn legacy_autostart_json_imports_once_without_mutation() {
    let dir = tempfile::tempdir().unwrap();
    let legacy_path = dir.path().join("autostart.json");
    let legacy_bytes = br#"{"startMinimized":false,"portalEnabled":true}"#;
    std::fs::write(&legacy_path, legacy_bytes).unwrap();

    let (app, handle) = app_in(dir.path(), None);
    handle.set_tray_available(true);
    let loaded = call(&app, "autostart.get", Value::Null).await.unwrap();
    assert!(!loaded.start_minimized);

    let updated = call(
        &app,
        "autostart.set_minimized",
        json!({ "startMinimized": true }),
    )
    .await
    .unwrap();
    assert!(updated.start_minimized);
    handle.flush().await.unwrap();

    assert_eq!(std::fs::read(&legacy_path).unwrap(), legacy_bytes);
}

#[tokio::test]
async fn tray_availability_gates_minimized_without_erasing_flag() {
    let (_dir, app, handle) = test_app();
    let offline = handle.set_tray_available(false);
    assert!(!offline.tray_available);
    assert!(!offline.start_minimized);
    assert_eq!(handle.slice().get(), offline);

    let via_rpc = call(&app, "autostart.get", Value::Null).await.unwrap();
    assert!(!via_rpc.tray_available);
    assert!(!via_rpc.start_minimized);

    let online = handle.set_tray_available(true);
    assert!(online.tray_available);
    assert!(online.start_minimized);
    assert_eq!(handle.slice().get(), online);
}

#[tokio::test]
async fn starts_hidden_checks_arg_flag_tray_and_restart() {
    let (_dir, app, handle) = test_app();
    let login = ["soundcloud-desktop", LOGIN_ARG];
    let normal = ["soundcloud-desktop"];

    assert!(!handle.starts_hidden_with(&login, false));
    handle.set_tray_available(true);
    assert!(handle.starts_hidden_with(&login, false));
    assert!(!handle.starts_hidden_with(&normal, false));
    assert!(!handle.starts_hidden_with(&login, true));

    handle.set_tray_available(false);
    assert!(!handle.starts_hidden_with(&login, false));
    handle.set_tray_available(true);
    assert!(handle.starts_hidden_with(&login, false));

    call(
        &app,
        "autostart.set_minimized",
        json!({ "startMinimized": false }),
    )
    .await
    .unwrap();
    assert!(!handle.starts_hidden_with(&login, false));
}

#[tokio::test]
async fn rpc_rejects_unknown_fields() {
    let (_dir, app, _handle) = test_app();
    let err = call(
        &app,
        "autostart.set_enabled",
        json!({ "enabled": true, "bogus": 1 }),
    )
    .await
    .unwrap_err();
    assert!(err.contains("unknown field"), "{err}");

    let err = call(
        &app,
        "autostart.set_minimized",
        json!({ "start_minimized": false, "bogus": 1 }),
    )
    .await
    .unwrap_err();
    assert!(err.contains("unknown field"), "{err}");
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[tokio::test]
async fn set_enabled_round_trip_writes_and_removes_os_entry() {
    let (dir, app, handle) = test_app();
    let entry_path = if cfg!(target_os = "macos") {
        dir.path()
            .join("autostart-os")
            .join("com.soundcloud.desktop.plist")
    } else {
        dir.path()
            .join("autostart-os")
            .join("soundcloud-desktop.desktop")
    };

    assert!(!entry_path.exists());
    let enabled = call(
        &app,
        "autostart.set_enabled",
        json!({ "enabled": true, "reason": "Start at login" }),
    )
    .await
    .unwrap();
    assert!(enabled.enabled);
    assert_eq!(handle.slice().get(), enabled);
    assert!(entry_path.exists());

    let text = std::fs::read_to_string(&entry_path).unwrap();
    assert!(text.contains("/opt/soundcloud/soundcloud-desktop"));
    assert!(text.contains(LOGIN_ARG));

    std::fs::remove_file(&entry_path).unwrap();
    let after_external_delete = call(&app, "autostart.get", Value::Null).await.unwrap();
    assert!(!after_external_delete.enabled);
    assert_eq!(handle.slice().get(), after_external_delete);

    let enabled_again = call(&app, "autostart.set_enabled", json!({ "enabled": true }))
        .await
        .unwrap();
    assert!(enabled_again.enabled);
    assert!(entry_path.exists());

    let disabled = call(
        &app,
        "autostart.set_enabled",
        json!({ "enabled": false, "reason": "" }),
    )
    .await
    .unwrap();
    assert!(!disabled.enabled);
    assert_eq!(handle.slice().get(), disabled);
    assert!(!entry_path.exists());
}
