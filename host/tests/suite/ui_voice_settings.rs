use crate::common;
#[path = "ui_voice_settings_support/samples.rs"]
mod samples;

use std::time::Duration;

use common::eventually;
use samples::{mark, row, sample_devices, sample_model};
use sc_app::{Change, Store};
use scd_host::{
    UI_VOICE_ACTIVATION_KEY, UI_VOICE_CREDITS_KEY, UI_VOICE_HERO_KEY, UI_VOICE_HISTORY_KEY,
    UI_VOICE_MEMORY_KEY, UI_VOICE_MICS_KEY, UI_VOICE_MODE_KEY, UI_VOICE_MODELS_SUMMARY_KEY,
    UI_VOICE_VOICES_KEY, UI_VOICE_YOU_KEY,
};
use scd_voice_agent::{
    NOTES_CAP, Slices, VoiceAccess, VoiceActivation, VoiceActivationPatch, VoiceHandle,
    VoiceHeadsetGesture, VoiceListenerPatch, VoiceMic, VoiceMode, VoiceModelId, VoiceModelProgress,
    VoiceModelState, VoiceModels, VoicePatch, VoiceSpeakPatch, VoiceUndo,
};
use serde_json::{Value, json};
use tokio::sync::broadcast;

const SETTINGS_KEYS: [&str; 9] = [
    UI_VOICE_HERO_KEY,
    UI_VOICE_MODE_KEY,
    UI_VOICE_MODELS_SUMMARY_KEY,
    UI_VOICE_ACTIVATION_KEY,
    UI_VOICE_MICS_KEY,
    UI_VOICE_VOICES_KEY,
    UI_VOICE_YOU_KEY,
    UI_VOICE_MEMORY_KEY,
    UI_VOICE_HISTORY_KEY,
];

async fn wait_slice(store: &Store, key: &'static str, check: impl Fn(&Value) -> bool) -> Value {
    eventually(key, || {
        let store = store.clone();
        let ok = store.get(key).is_some_and(|v| check(&v.value));
        async move { ok }
    })
    .await;
    store.get(key).unwrap().value.as_ref().clone()
}

fn collect(bus: &mut broadcast::Receiver<Change>) -> Vec<String> {
    let mut keys = Vec::new();
    while let Ok(Change::Slice(slice)) = bus.try_recv() {
        if slice.key.starts_with("ui.voice_") {
            keys.push(slice.key.to_string());
        }
    }
    keys
}

#[tokio::test]
async fn ui_voice_settings_hidden_publishes_zero_and_rebuilds_once_on_show() {
    let fixture = common::start().await;
    let app = fixture.host.app();
    let (store, slices) = (app.store(), app.state::<Slices>());
    fixture.host.set_surface("main", false);
    tokio::time::sleep(Duration::from_millis(80)).await;
    let mut bus = store.bus().subscribe();

    slices.access.put(VoiceAccess {
        star: true,
        mic: VoiceMic::Granted,
        models_ready: false,
        needed: vec![VoiceModelId::SileroVad],
    });
    let handle = app.state::<VoiceHandle>();
    let _ = handle.patch(VoicePatch {
        mode: Some(VoiceMode::Hybrid),
        activation: Some(VoiceActivationPatch {
            hotkey: Some(Some("Alt+Space".into())),
            ..VoiceActivationPatch::default()
        }),
        speak: Some(VoiceSpeakPatch {
            voice: Some("moriarty".into()),
            ..VoiceSpeakPatch::default()
        }),
        listener: Some(VoiceListenerPatch {
            name: Some("Alex".into()),
            ..VoiceListenerPatch::default()
        }),
        ..VoicePatch::default()
    });
    handle.remember_note("loves synthwave");
    slices.devices.put(sample_devices());
    slices.models.put(VoiceModels {
        models: vec![sample_model(
            VoiceModelId::SileroVad,
            1000,
            400,
            VoiceModelState::Partial,
        )],
    });
    handle.add_row(row("h1", false, Vec::new()));
    tokio::time::sleep(Duration::from_millis(80)).await;
    let hidden = collect(&mut bus);
    for key in SETTINGS_KEYS {
        assert!(!hidden.iter().any(|k| k == key), "hidden published {key}");
    }

    fixture.host.set_surface("main", true);
    wait_slice(store, UI_VOICE_HISTORY_KEY, |v| {
        v["rows"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;
    let shown = collect(&mut bus);
    for key in SETTINGS_KEYS {
        assert_eq!(shown.iter().filter(|k| k.as_str() == key).count(), 1);
    }

    slices.devices.put(sample_devices());
    tokio::time::sleep(Duration::from_millis(80)).await;
    assert!(collect(&mut bus).iter().all(|k| k != UI_VOICE_MICS_KEY));
}

#[tokio::test]
async fn ui_voice_settings_rust_rules_timeouts_memory_credits_and_labels() {
    let fixture = common::start().await;
    let app = fixture.host.app();
    let (store, slices) = (app.store(), app.state::<Slices>());
    fixture.host.set_surface("main", true);

    let act = wait_slice(store, UI_VOICE_ACTIVATION_KEY, |v| {
        v["follow_after_options"]
            .as_array()
            .is_some_and(|a| a.len() == 3)
    })
    .await;
    assert_eq!(
        act["follow_after_options"],
        json!([{"seconds":0,"selected":false},{"seconds":5,"selected":true},{"seconds":10,"selected":false}])
    );
    assert_eq!(
        act["follow_talk_options"],
        json!([{"seconds":10,"selected":false},{"seconds":20,"selected":true},{"seconds":40,"selected":false}])
    );

    let credits = store.get(UI_VOICE_CREDITS_KEY).unwrap().value;
    assert_eq!(credits["total"], 18);
    assert_eq!(credits["groups"].as_array().unwrap().len(), 3);

    let handle = app.state::<VoiceHandle>();
    for i in 0..NOTES_CAP {
        handle.remember_note(&format!("note-{i}"));
    }
    handle.arm_notes();
    let mem = wait_slice(store, UI_VOICE_MEMORY_KEY, |v| {
        v["count"] == NOTES_CAP && v["armed"] == true
    })
    .await;
    assert_eq!(mem["full"], true);

    slices.undo.put(Some(VoiceUndo {
        id: "h-two".into(),
        until: 9_999_999_999_999,
    }));
    handle.add_row(row(
        "h-three",
        false,
        vec![mark("like"), mark("effect"), mark("queue")],
    ));
    handle.add_row(row("h-two", true, vec![mark("like"), mark("effect")]));
    let hist = wait_slice(store, UI_VOICE_HISTORY_KEY, |v| {
        v["rows"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    assert_eq!(hist["rows"][0]["undoable"], true);
    assert_eq!(hist["rows"][0]["reply"]["show_labels"], true);
    assert_eq!(hist["rows"][1]["reply"]["show_labels"], false);
}

#[tokio::test]
async fn ui_voice_settings_controls_and_progress_isolation_work() {
    let fixture = common::start().await;
    let app = fixture.host.app();
    let (store, slices) = (app.store(), app.state::<Slices>());
    fixture.host.set_surface("main", true);
    slices.devices.put(sample_devices());

    let bad = app
        .dispatch(
            "ui.voice_record_hotkey",
            json!({"code":"KeyV","ctrl":false,"alt":false,"shift":false,"meta":false}),
        )
        .await
        .unwrap();
    assert_eq!(bad, false);
    let ok = app
        .dispatch(
            "ui.voice_record_hotkey",
            json!({"code":"Space","ctrl":false,"alt":true,"shift":false,"meta":false}),
        )
        .await
        .unwrap();
    assert_eq!(ok, true);
    app.dispatch("ui.voice_clear_hotkey", json!(null))
        .await
        .unwrap();
    app.dispatch("ui.voice_set_headset_gesture", json!({"gesture":"triple"}))
        .await
        .unwrap();
    slices.activation.put(VoiceActivation {
        hotkey: None,
        headset_learn: None,
        headset_bound: Some(VoiceHeadsetGesture::Triple),
    });
    app.dispatch("ui.voice_toggle_mic_device", json!({"id":"mic-bt"}))
        .await
        .unwrap();
    app.dispatch("ui.voice_set_speak_mode", json!({"mode":"device"}))
        .await
        .unwrap();
    slices.models.put(VoiceModels {
        models: vec![sample_model(
            VoiceModelId::QwenLoli,
            1_000_000,
            200_000,
            VoiceModelState::Downloading,
        )],
    });
    wait_slice(store, UI_VOICE_ACTIVATION_KEY, |v| {
        v["headset_phase"] == "learned"
    })
    .await;
    wait_slice(store, UI_VOICE_MICS_KEY, |v| {
        v["inputs"][1]["bt_warning"] == true
    })
    .await;
    wait_slice(store, UI_VOICE_VOICES_KEY, |v| {
        v["speak_device"] == "out-builtin"
    })
    .await;
    wait_slice(store, UI_VOICE_MODELS_SUMMARY_KEY, |v| {
        v["downloading"] == true
    })
    .await;

    let mut bus = store.bus().subscribe();
    slices.progress.set(
        "qwen-loli",
        VoiceModelProgress {
            state: VoiceModelState::Downloading,
            done: 450_000,
            total: 1_000_000,
        },
    );
    wait_slice(store, UI_VOICE_MODELS_SUMMARY_KEY, |v| v["percent"] == 45).await;
    let published = collect(&mut bus);
    assert!(published.contains(&UI_VOICE_MODELS_SUMMARY_KEY.to_owned()));
    for key in [
        UI_VOICE_HERO_KEY,
        UI_VOICE_MODE_KEY,
        UI_VOICE_MICS_KEY,
        UI_VOICE_VOICES_KEY,
        UI_VOICE_YOU_KEY,
        UI_VOICE_MEMORY_KEY,
    ] {
        assert!(!published.contains(&key.to_owned()));
    }
}

#[tokio::test]
async fn ui_voice_settings_mode_switching_qwen_and_endpoint() {
    let fixture = common::start().await;
    let app = fixture.host.app();
    let store = app.store();
    fixture.host.set_surface("main", true);

    let mode = wait_slice(store, UI_VOICE_MODE_KEY, |v| {
        v["options"].as_array().is_some_and(|a| a.len() == 4)
    })
    .await;
    assert_eq!(mode["mode"], "pc");
    assert_eq!(mode["qwen_models"].as_array().unwrap().len(), 4);

    app.dispatch("ui.voice_set_mode", json!({"mode": "server"}))
        .await
        .unwrap();
    wait_slice(store, UI_VOICE_MODE_KEY, |v| v["mode"] == "server").await;
    wait_slice(store, UI_VOICE_ACTIVATION_KEY, |v| {
        v["wake_supported"] == false
    })
    .await;
    wait_slice(store, UI_VOICE_VOICES_KEY, |v| v["server_locked"] == true).await;

    app.dispatch("ui.voice_set_mode", json!({"mode": "hybrid"}))
        .await
        .unwrap();
    wait_slice(store, UI_VOICE_MODE_KEY, |v| v["mode"] == "hybrid").await;
    wait_slice(store, UI_VOICE_ACTIVATION_KEY, |v| {
        v["wake_supported"] == true
    })
    .await;
    wait_slice(store, UI_VOICE_VOICES_KEY, |v| v["server_locked"] == true).await;

    app.dispatch("ui.voice_set_mode", json!({"mode": "pc"}))
        .await
        .unwrap();
    wait_slice(store, UI_VOICE_VOICES_KEY, |v| v["server_locked"] == false).await;

    app.dispatch("ui.voice_set_mode", json!({"mode": "custom"}))
        .await
        .unwrap();
    let custom = wait_slice(store, UI_VOICE_MODE_KEY, |v| v["mode"] == "custom").await;
    assert_eq!(custom["custom_source"], "local_qwen");

    app.dispatch("ui.voice_select_qwen", json!({"id": "qwen-llm-4b"}))
        .await
        .unwrap();
    wait_slice(store, UI_VOICE_MODE_KEY, |v| {
        v["selected_qwen"] == "qwen-llm-4b"
    })
    .await;

    app.dispatch("ui.voice_set_llm_source", json!({"source": "endpoint"}))
        .await
        .unwrap();
    wait_slice(store, UI_VOICE_MODE_KEY, |v| {
        v["custom_source"] == "endpoint"
    })
    .await;

    app.dispatch(
        "ui.voice_save_endpoint",
        json!({
            "compat": "claude",
            "base_url": "https://api.anthropic.com",
            "model": "claude-sonnet-5-5"
        }),
    )
    .await
    .unwrap();
    let saved = wait_slice(store, UI_VOICE_MODE_KEY, |v| {
        v["endpoint_compat"] == "claude"
            && v["endpoint_base_url"] == "https://api.anthropic.com"
            && v["endpoint_model"] == "claude-sonnet-5-5"
    })
    .await;
    assert_eq!(saved["has_api_key"], false);
    assert_eq!(saved["endpoint_configured"], true);
}
