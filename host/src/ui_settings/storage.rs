use sc_app::App;
use serde_json::Value;

use super::types::{SettingsStorageView, SettingsTranscodeView};

pub(super) fn is_chat_shown(app: &App) -> bool {
    let config = app.store().get(sc_chat_app::CONFIG_KEY);
    let enabled = config
        .as_ref()
        .and_then(|msg| msg.value.get("enabled"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let phase = app.store().get(sc_chat_app::STATUS_KEY).and_then(|msg| {
        msg.value
            .get("phase")
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    enabled || matches!(phase.as_deref(), Some("ready" | "syncing" | "setup"))
}

pub(super) async fn read_storage(app: &App) -> SettingsStorageView {
    let audio_bytes = dispatch_u64(app, "cache.size").await;
    let liked_bytes = dispatch_u64(app, "cache.liked_size").await;
    let image_bytes = dispatch_u64(app, "image_cache.size").await;
    let video_bytes = dispatch_u64(app, "video.cache_size").await;
    let raw = app
        .dispatch("cache.transcode_status", Value::Null)
        .await
        .unwrap_or(Value::Null);
    let transcode = SettingsTranscodeView {
        ffmpeg: raw
            .get("ffmpeg")
            .and_then(Value::as_str)
            .unwrap_or("idle")
            .to_owned(),
        incoming: raw.get("incoming").and_then(Value::as_u64).unwrap_or(0) as u32,
        incoming_bytes: raw
            .get("incoming_bytes")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        transcoding: raw.get("transcoding").and_then(Value::as_u64).unwrap_or(0) as u32,
        clean: raw.get("clean").and_then(Value::as_u64).unwrap_or(0) as u32,
        clean_bytes: raw.get("clean_bytes").and_then(Value::as_u64).unwrap_or(0),
    };
    SettingsStorageView {
        audio_bytes,
        liked_bytes,
        image_bytes,
        video_bytes,
        total_bytes: audio_bytes
            .saturating_add(liked_bytes)
            .saturating_add(image_bytes)
            .saturating_add(video_bytes),
        transcode,
        loading: false,
    }
}

async fn dispatch_u64(app: &App, method: &str) -> u64 {
    app.dispatch(method, Value::Null)
        .await
        .ok()
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
}
