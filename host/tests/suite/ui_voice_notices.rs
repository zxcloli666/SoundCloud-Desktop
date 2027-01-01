use crate::common;

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::path::Path;

use common::eventually;
use scd_host::{ToastTone, UI_TOASTS_KEY, toast_from_event};
use scd_voice_agent::{NOTES_CAP, NOTICE_EVENT, VoiceHandle, VoiceNotice, VoiceNoticeKind};
use serde_json::json;

async fn wait_for_toast(app: &sc_app::App, key: &str) {
    let want = key.to_owned();
    let store = app.store().clone();
    eventually(&format!("toast {want}"), || {
        let store = store.clone();
        let want = want.clone();
        async move {
            store.get(UI_TOASTS_KEY).is_some_and(|v| {
                v.value
                    .as_array()
                    .is_some_and(|arr| arr.iter().any(|t| t["key"] == want && t["tone"] == "bad"))
            })
        }
    })
    .await;
}

async fn clear_toasts(app: &sc_app::App) {
    let ids: Vec<u64> = app
        .store()
        .get(UI_TOASTS_KEY)
        .and_then(|v| v.value.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|t| t["id"].as_u64())
        .collect();
    for id in ids {
        let _ = app.dispatch("ui.dismiss_toast", json!({ "id": id })).await;
    }
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) {
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn every_voice_notice_kind_maps_to_a_typed_bad_toast() {
    let fixture = common::start().await;
    let store = fixture.host.app().store();
    let cases = [
        (
            VoiceNoticeKind::ModelDownloadFailed,
            "voice.failed.model_download",
        ),
        (
            VoiceNoticeKind::ModelDeleteFailed,
            "voice.failed.model_delete",
        ),
        (
            VoiceNoticeKind::ModelCancelFailed,
            "voice.failed.model_cancel",
        ),
        (VoiceNoticeKind::MicAccessFailed, "voice.failed.mic_access"),
        (VoiceNoticeKind::NotesAddFailed, "voice.failed.notes_add"),
        (
            VoiceNoticeKind::NotesForgetFailed,
            "voice.failed.notes_forget",
        ),
        (
            VoiceNoticeKind::HistoryClearFailed,
            "voice.failed.history_clear",
        ),
        (VoiceNoticeKind::UndoFailed, "voice.failed.undo"),
        (VoiceNoticeKind::PreviewFailed, "voice.failed.preview"),
        (
            VoiceNoticeKind::DevicesRescanFailed,
            "voice.failed.devices_rescan",
        ),
        (VoiceNoticeKind::HotkeyFailed, "voice.failed.hotkey"),
        (VoiceNoticeKind::PatchFailed, "voice.failed.patch"),
    ];
    for (kind, expected_key) in cases {
        let payload = serde_json::to_value(VoiceNotice { kind }).unwrap();
        let spec = toast_from_event(store, NOTICE_EVENT, &payload).unwrap();
        assert_eq!(spec.key, expected_key);
        assert_eq!(spec.tone, ToastTone::Bad);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn failing_voice_actions_emit_typed_notices_into_ui_toasts() {
    let fixture = common::start().await;
    let app = fixture.host.app().clone();
    fixture.host.set_surface("main", true);

    assert!(
        app.dispatch("voice.model_download", json!({ "id": "silero-vad" }))
            .await
            .is_err()
    );
    wait_for_toast(&app, "voice.failed.model_download").await;
    clear_toasts(&app).await;

    assert!(
        app.dispatch("voice.model_delete", json!({ "id": "silero-vad" }))
            .await
            .is_err()
    );
    wait_for_toast(&app, "voice.failed.model_delete").await;
    clear_toasts(&app).await;

    assert!(
        app.dispatch("voice.model_cancel", json!({ "id": "silero-vad" }))
            .await
            .is_err()
    );
    wait_for_toast(&app, "voice.failed.model_cancel").await;
    clear_toasts(&app).await;

    assert!(app.dispatch("voice.mic_access", json!(null)).await.is_err());
    wait_for_toast(&app, "voice.failed.mic_access").await;
    clear_toasts(&app).await;

    let handle = app.state::<VoiceHandle>();
    for i in 0..NOTES_CAP {
        handle.remember_note(&format!("item-{i}"));
    }
    assert!(
        app.dispatch("voice.notes_add", json!({ "text": "overflow" }))
            .await
            .is_err()
    );
    wait_for_toast(&app, "voice.failed.notes_add").await;
    clear_toasts(&app).await;

    assert!(
        app.dispatch("voice.notes_forget", json!({ "index": 999 }))
            .await
            .is_err()
    );
    wait_for_toast(&app, "voice.failed.notes_forget").await;
    clear_toasts(&app).await;

    assert!(
        app.dispatch("voice.undo", json!({ "id": "missing" }))
            .await
            .is_err()
    );
    wait_for_toast(&app, "voice.failed.undo").await;
    clear_toasts(&app).await;

    assert!(
        app.dispatch("ui.voice_toggle_preview", json!({ "voice": "loli" }))
            .await
            .is_err()
    );
    wait_for_toast(&app, "voice.failed.preview").await;
    clear_toasts(&app).await;

    assert!(
        app.dispatch("ui.voice_rescan_devices", json!({ "silent": false }))
            .await
            .is_err()
    );
    wait_for_toast(&app, "voice.failed.devices_rescan").await;
    clear_toasts(&app).await;

    assert!(
        app.dispatch(
            "voice.patch",
            json!({ "activation": { "hotkey": "NotAKey" } })
        )
        .await
        .is_err()
    );
    wait_for_toast(&app, "voice.failed.patch").await;
    clear_toasts(&app).await;

    #[cfg(unix)]
    {
        let root = std::process::Command::new("id")
            .arg("-u")
            .output()
            .ok()
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .is_some_and(|uid| uid.trim() == "0");
        if root {
            return;
        }
        handle.add_row(scd_voice_agent::VoiceHistoryRow {
            id: "h-1".into(),
            at: 1_700_000_000_000,
            source: scd_voice_agent::VoiceSource::Typed,
            heard: "like".into(),
            intents: vec![scd_voice_agent::VoiceIntent::Like],
            label: "Liked".into(),
            result: scd_voice_agent::VoiceRowResult::Done,
            undoable: false,
            reply: None,
        });
        handle.flush().await.unwrap();
        let state_dir = app.config().data_dir.join("state");
        set_mode(&state_dir, 0o555);
        let hist_res = app.dispatch("voice.history_clear", json!(null)).await;
        let hk_res = app
            .dispatch(
                "ui.voice_record_hotkey",
                json!({ "code": "Space", "ctrl": false, "alt": true, "shift": false, "meta": false }),
            )
            .await;
        set_mode(&state_dir, 0o755);

        assert!(hist_res.is_err());
        wait_for_toast(&app, "voice.failed.history_clear").await;
        assert!(hk_res.is_err());
        wait_for_toast(&app, "voice.failed.hotkey").await;
    }
}
