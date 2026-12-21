use crate::common;

use common::{eventually, next_slice, subscribe};
use reqwest::StatusCode;
use sc_audio::Engine;
use scd_autostart::AutostartConfig;
use scd_host::{UI_SETTINGS_ACTIONS_KEY, UI_TOASTS_KEY};
use scd_tray::{
    CloseDecision, ClosePreference, MenuChange, TrayBackend, TrayConfig, TrayDriver, TrayHandle,
    TrayIconImage, TrayShellEvent,
};
use serde_json::{Value, json};

fn toasts_of(fixture: &common::Fixture) -> Vec<Value> {
    fixture
        .host
        .app()
        .store()
        .get(UI_TOASTS_KEY)
        .and_then(|s| s.value.as_array().cloned())
        .unwrap_or_default()
}

fn has_toast(fixture: &common::Fixture, key: &str, tone: &str) -> bool {
    toasts_of(fixture)
        .iter()
        .any(|t| t["key"] == key && t["tone"] == tone)
}

fn actions_of(fixture: &common::Fixture) -> Value {
    (*fixture
        .host
        .app()
        .store()
        .get(UI_SETTINGS_ACTIONS_KEY)
        .unwrap()
        .value)
        .clone()
}

async fn post_status(
    fixture: &common::Fixture,
    cookie: &str,
    method: &str,
    args: Value,
) -> StatusCode {
    fixture
        .client
        .post(format!("{}/rpc/{method}", fixture.base))
        .header("cookie", cookie)
        .json(&args)
        .send()
        .await
        .unwrap()
        .status()
}

async fn step_scale(fixture: &common::Fixture, cookie: &str, action: &str) -> i64 {
    fixture
        .rpc(
            cookie,
            "settings.desktop_step_scale",
            json!({ "action": action }),
        )
        .await["ui_scale"]
        .as_i64()
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn output_switch_ok_and_failed_emit_toasts_and_respect_show_error_toasts() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let _ = subscribe(
        &mut socket,
        &[
            sc_player::OUTPUT_KEY,
            UI_TOASTS_KEY,
            UI_SETTINGS_ACTIONS_KEY,
        ],
    )
    .await;

    fixture
        .host
        .app()
        .state::<Engine>()
        .simulate_outputs(&["speakers", "headset"]);

    fixture
        .rpc(
            &cookie,
            "ui.settings_set_output",
            json!({ "device": "headset" }),
        )
        .await;
    assert_eq!(
        next_slice(&mut socket, sc_player::OUTPUT_KEY).await["selected"],
        "headset"
    );
    assert_eq!(actions_of(&fixture)["output_switching"], false);
    assert!(has_toast(&fixture, "audio.device_switched", "ok"));

    let bad = json!({ "device": "nonexistent-device-for-test" });
    assert_ne!(
        post_status(&fixture, &cookie, "ui.settings_set_output", bad.clone()).await,
        StatusCode::OK
    );
    assert_eq!(actions_of(&fixture)["output_switching"], false);
    assert!(has_toast(&fixture, "audio.device_failed", "bad"));

    fixture
        .rpc(
            &cookie,
            "settings.patch",
            json!({ "show_error_toasts": false }),
        )
        .await;
    let before = toasts_of(&fixture)
        .iter()
        .filter(|t| t["key"] == "audio.device_failed")
        .count();
    assert_ne!(
        post_status(&fixture, &cookie, "ui.settings_set_output", bad).await,
        StatusCode::OK
    );
    tokio::time::sleep(std::time::Duration::from_millis(60)).await;
    let after = toasts_of(&fixture)
        .iter()
        .filter(|t| t["key"] == "audio.device_failed")
        .count();
    assert_eq!(after, before);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn autostart_denied_and_failed_emit_toasts() {
    let denied = common::start_custom(|_| {}, |s| s.autostart = AutostartConfig::denied()).await;
    let cookie = denied.login().await;
    denied
        .rpc(
            &cookie,
            "ui.settings_set_autostart",
            json!({ "enabled": true, "reason": "Start at login" }),
        )
        .await;
    assert_eq!(actions_of(&denied)["autostart_saving"], false);
    assert!(has_toast(&denied, "autostart.denied", "warn"));

    let failing = common::start_custom(|_| {}, |s| s.autostart = AutostartConfig::failing()).await;
    let cookie = failing.login().await;
    assert_ne!(
        post_status(
            &failing,
            &cookie,
            "ui.settings_set_autostart",
            json!({ "enabled": true }),
        )
        .await,
        StatusCode::OK
    );
    assert_eq!(actions_of(&failing)["autostart_saving"], false);
    assert!(has_toast(&failing, "autostart.failed", "bad"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn scale_step_clamps_resets_and_dedups_toast() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let _ = subscribe(&mut socket, &[UI_TOASTS_KEY]).await;

    assert_eq!(step_scale(&fixture, &cookie, "in").await, 110);
    assert_eq!(step_scale(&fixture, &cookie, "in").await, 120);
    eventually("deduped scale toast", || async {
        let items = toasts_of(&fixture);
        items.len() == 1 && items[0]["key"] == "ui.scale" && items[0]["text"] == "120"
    })
    .await;

    for _ in 0..5 {
        step_scale(&fixture, &cookie, "in").await;
    }
    assert_eq!(step_scale(&fixture, &cookie, "in").await, 130);
    assert_eq!(step_scale(&fixture, &cookie, "reset").await, 100);
    for _ in 0..5 {
        step_scale(&fixture, &cookie, "out").await;
    }
    assert_eq!(step_scale(&fixture, &cookie, "out").await, 80);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn cache_clear_hotkey_record_and_diag_report_update_actions_and_toasts() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;

    fixture
        .rpc(
            &cookie,
            "ui.settings_clear_cache",
            json!({ "kind": "audio" }),
        )
        .await;
    assert_eq!(actions_of(&fixture)["cache_clearing"], Value::Null);
    assert!(has_toast(&fixture, "cache.cleared", "ok"));

    let rejected = fixture
        .rpc(
            &cookie,
            "ui.settings_record_hotkey",
            json!({
                "action": "mute", "code": "KeyM",
                "ctrl": false, "alt": false, "shift": false, "meta": false
            }),
        )
        .await;
    assert_eq!(rejected, false);
    assert_eq!(actions_of(&fixture)["hotkey_problem"]["action"], "mute");
    assert_eq!(
        actions_of(&fixture)["hotkey_problem"]["problem"],
        "needs_modifier"
    );

    let accepted = fixture
        .rpc(
            &cookie,
            "ui.settings_record_hotkey",
            json!({
                "action": "mute", "code": "KeyM",
                "ctrl": true, "alt": true, "shift": false, "meta": false
            }),
        )
        .await;
    assert_eq!(accepted, true);
    assert_eq!(actions_of(&fixture)["hotkey_problem"], Value::Null);
    assert!(has_toast(&fixture, "hotkeys.saved", "ok"));

    assert_eq!(
        post_status(
            &fixture,
            &cookie,
            "ui.push_toast",
            json!({ "tone": "ok", "key": "nope" }),
        )
        .await,
        StatusCode::NOT_FOUND
    );
}

struct OnlineTray;

impl TrayDriver for OnlineTray {
    fn backend(&self) -> TrayBackend {
        TrayBackend::Native
    }
    fn available(&self) -> bool {
        true
    }
    fn apply_menu(&self, _: &[MenuChange]) {}
    fn set_icon(&self, _: &TrayIconImage) {}
    fn set_tooltip(&self, _: &str) {}
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn close_prompt_choose_save_failure_emits_toast_and_still_hides() {
    let fixture = common::start_custom(
        |_| {},
        |s| {
            s.tray =
                TrayConfig::custom(Box::new(OnlineTray), None).with_data_dir(s.data_dir.clone())
        },
    )
    .await;
    let cookie = fixture.login().await;
    let tray = fixture.host.app().state::<TrayHandle>().clone();
    let mut shell = tray.shell_events();
    let doc_path = fixture.dir.path().join("state/desktop-settings.json");
    let _ = std::fs::remove_file(&doc_path);
    std::fs::create_dir_all(&doc_path).unwrap();

    tray.set_close_preference(ClosePreference::Ask);
    assert_eq!(tray.request_close(), CloseDecision::Ask);
    assert!(tray.status().close_prompt_open);
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::AskClose));

    let args = json!({ "action": "tray", "remember": true });
    fixture.rpc(&cookie, "tray.close_prompt_choose", args).await;
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::HideWindow));
    assert!(!tray.status().close_prompt_open);
    assert_eq!(tray.status().close_decision, CloseDecision::Ask);
    eventually("close save failed toast", || async {
        has_toast(&fixture, "tray.close_save_failed", "bad")
    })
    .await;
    let _ = std::fs::remove_dir_all(&doc_path);
}
