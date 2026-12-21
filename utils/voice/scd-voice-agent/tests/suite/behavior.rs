use crate::common;

use std::sync::atomic::Ordering;

use common::{Started, start};
use sc_settings::Language;
use scd_voice_agent::{HOTKEY_DUPLICATE, HOTKEY_INVALID, VoiceLanguage};
use serde_json::json;

async fn fresh(language: Language) -> (tempfile::TempDir, Started) {
    let dir = tempfile::tempdir().unwrap();
    let started = start(dir.path(), language);
    started.voice.flush().await.unwrap();
    (dir, started)
}

async fn call(started: &Started, method: &str, args: serde_json::Value) -> serde_json::Value {
    started.app.dispatch(method, args).await.unwrap()
}

#[tokio::test]
async fn the_default_language_follows_the_app_language() {
    let (_ru, ru) = fresh(Language::Ru).await;
    assert_eq!(ru.voice.config().language, VoiceLanguage::Ru);
    let (_en, en) = fresh(Language::En).await;
    assert_eq!(en.voice.config().language, VoiceLanguage::En);
    let (_ko, ko) = fresh(Language::Ko).await;
    assert_eq!(ko.voice.config().language, VoiceLanguage::En);
    assert_eq!(ru.slice("voice.config")["language"], "ru");
}

#[tokio::test]
async fn the_language_stays_after_the_app_language_changes() {
    let dir = tempfile::tempdir().unwrap();
    let first = start(dir.path(), Language::Ru);
    first.voice.flush().await.unwrap();
    drop(first);
    let second = start(dir.path(), Language::En);
    assert_eq!(second.voice.config().language, VoiceLanguage::Ru);
}

#[tokio::test]
async fn defaults_match_the_old_app() {
    let (_dir, started) = fresh(Language::En).await;
    let view = started.slice("voice.config");
    let hotkey = if cfg!(target_os = "macos") {
        "Shift+Super+Space"
    } else {
        "Control+Shift+Space"
    };
    assert_eq!(view["activation"]["hotkey"], hotkey);
    assert_eq!(view["speak"]["voice"], "loli");
    assert_eq!(view["duck"], 0.3);
    assert_eq!(view["llm"], true);
    assert_eq!(view["follow"], json!({"after": 5.0, "talk": 20.0}));
    assert_eq!(view["gender"], "female");
}

#[tokio::test]
async fn a_patch_writes_only_the_config_doc() {
    let dir = tempfile::tempdir().unwrap();
    common::put_legacy(dir.path(), "v1.json");
    let started = start(dir.path(), Language::En);
    started.voice.flush().await.unwrap();
    let state = dir.path().join("state");
    let stamp = |name: &str| {
        let path = state.join(name);
        (
            std::fs::read(&path).unwrap(),
            std::fs::metadata(&path).unwrap().modified().unwrap(),
        )
    };
    let others = [
        "voice-history.json",
        "voice-notes.json",
        "voice-wake.json",
        "voice-readings.json",
    ];
    let before: Vec<_> = others.iter().map(|name| stamp(name)).collect();
    let config_before = stamp("voice-config.json");
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    call(
        &started,
        "voice.patch",
        json!({"enabled": true, "speak": {"voice": "moriarty", "speed": 1.2}}),
    )
    .await;
    started.voice.flush().await.unwrap();
    let after: Vec<_> = others.iter().map(|name| stamp(name)).collect();
    assert_eq!(before, after);
    assert_ne!(config_before, stamp("voice-config.json"));
    let view = started.slice("voice.config");
    assert_eq!(view["enabled"], true);
    assert_eq!(view["gender"], "male");
    assert_eq!(view["speak"]["speed"], 1.2);
}

#[tokio::test]
async fn slices_publish_only_on_a_real_change() {
    let (_dir, started) = fresh(Language::En).await;
    let version = started.version();
    call(&started, "voice.patch", json!({})).await;
    call(
        &started,
        "voice.patch",
        json!({"llm": true, "speak": {"voice": "loli"}}),
    )
    .await;
    call(&started, "voice.history_clear", json!(null)).await;
    call(&started, "voice.notes_clear", json!(null)).await;
    started.voice.refresh_wake();
    assert_eq!(started.version(), version);
    call(&started, "voice.patch", json!({"llm": false})).await;
    assert_eq!(started.version(), version + 1);
    call(&started, "voice.patch", json!({"llm": false})).await;
    assert_eq!(started.version(), version + 1);
    started.voice.mark_wake(false);
    assert_eq!(started.version(), version + 2);
    assert_eq!(started.slice("voice.wake")["false_today"], 1);
}

#[tokio::test]
async fn the_wake_view_moves_with_time() {
    let (_dir, started) = fresh(Language::En).await;
    started.voice.mark_wake(true);
    assert_eq!(started.slice("voice.wake")["hours"][23]["ok"], 1);
    let version = started.version();
    started.time.fetch_add(3_600_000, Ordering::SeqCst);
    started.voice.refresh_wake();
    assert_eq!(started.version(), version + 1);
    assert_eq!(started.slice("voice.wake")["hours"][22]["ok"], 1);
    started.time.fetch_add(24 * 3_600_000, Ordering::SeqCst);
    started.voice.refresh_wake();
    assert!(started.voice.wake_marks().is_empty());
    assert_eq!(started.slice("voice.wake")["hours"][22]["ok"], 0);
}

#[tokio::test]
async fn notes_are_forgotten_by_index() {
    let dir = tempfile::tempdir().unwrap();
    common::put_legacy(dir.path(), "oversized.json");
    let started = start(dir.path(), Language::En);
    call(&started, "voice.notes_forget", json!({"index": 0})).await;
    assert_eq!(started.voice.notes().len(), 29);
    assert_eq!(started.voice.notes()[0], "заметка 1");
    let error = started
        .app
        .dispatch("voice.notes_forget", json!({"index": 99}))
        .await
        .unwrap_err();
    assert_eq!(error.code, "bad_args");
    call(&started, "voice.notes_clear", json!(null)).await;
    assert!(started.slice("voice.notes").as_array().unwrap().is_empty());
    call(&started, "voice.history_clear", json!(null)).await;
    assert!(
        started
            .slice("voice.history")
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn bad_hotkeys_are_rejected_and_change_nothing() {
    let (_dir, started) = fresh(Language::En).await;
    let version = started.version();
    for raw in ["Nonsense+Key", "Space", "Control+Shift+Mouse9"] {
        let error = started
            .app
            .dispatch("voice.patch", json!({"activation": {"hotkey": raw}}))
            .await
            .unwrap_err();
        assert_eq!(error.code, HOTKEY_INVALID, "{raw}");
    }
    assert_eq!(started.version(), version);
}

#[tokio::test]
async fn a_hotkey_taken_by_a_global_action_is_a_duplicate_only_while_those_are_on() {
    let (_dir, started) = fresh(Language::En).await;
    let taken = json!({"activation": {"hotkey": "Control+Alt+Space"}});
    call(&started, "voice.patch", taken.clone()).await;
    assert_eq!(
        started.slice("voice.config")["activation"]["hotkey"],
        "Control+Alt+Space"
    );
    started
        .desktop
        .update(|settings| settings.global_hotkeys_enabled = true);
    let version = started.version();
    let error = started
        .app
        .dispatch(
            "voice.patch",
            json!({"activation": {"hotkey": " Control+Alt+Space "}}),
        )
        .await;
    let error = error.unwrap_err();
    assert_eq!(error.code, HOTKEY_DUPLICATE);
    assert_eq!(error.message, "play_pause");
    assert_eq!(started.version(), version);
    call(
        &started,
        "voice.patch",
        json!({"activation": {"hotkey": "Control+Alt+KeyV"}}),
    )
    .await;
    call(
        &started,
        "voice.patch",
        json!({"activation": {"hotkey": null}}),
    )
    .await;
    assert!(started.slice("voice.config")["activation"]["hotkey"].is_null());
}

#[tokio::test]
async fn unknown_patch_fields_are_refused() {
    let (_dir, started) = fresh(Language::En).await;
    let error = started
        .app
        .dispatch("voice.patch", json!({"speak": {"volume": 3}}))
        .await
        .unwrap_err();
    assert_eq!(error.code, "bad_args");
    call(
        &started,
        "voice.patch",
        json!({"speak": {"speed": 99, "pitch": -99}}),
    )
    .await;
    let view = started.slice("voice.config");
    assert_eq!(view["speak"]["speed"], 2.0);
    assert_eq!(view["speak"]["pitch"], -12.0);
}
