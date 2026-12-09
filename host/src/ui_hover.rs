use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::{App, Builder, Store};
use sc_cache::{Ask, Cache, PlaybackQuality};
use sc_model::Track;
use sc_player::{NOW_KEY, PlayerPreviewKind, PlayerPreviewPlay, PlayerPreviewStop};
use sc_rpc::RpcError;
use sc_settings::SettingsHandle;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::ui_collection::save::preload_hover_track;

const HOVER_DEBOUNCE: Duration = Duration::from_millis(1000);
const HOVER_WINDOW_MS: u64 = 15_000;
const LOCAL_PREFIX: &str = "local:track:";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HoverTrackArgs {
    pub urn: Option<String>,
    #[serde(default)]
    pub preview: bool,
    #[serde(default)]
    pub hard: bool,
}

#[derive(Clone, Default)]
pub(crate) struct HoverController {
    task: Arc<Mutex<Option<AbortHandle>>>,
}

impl HoverController {
    pub(crate) fn set_task(&self, next: Option<AbortHandle>) {
        let mut guard = self.task.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(prev) = guard.take() {
            prev.abort();
        }
        *guard = next;
    }
}

pub(crate) fn register(app: &mut Builder) {
    app.provide(HoverController::default());
    app.method("ui.hover_track", hover_track);
}

pub(crate) fn bind(app: &App) -> AbortHandle {
    let watch_app = app.clone();
    let mut drawing = app.watch_drawing();
    app.runtime()
        .spawn(async move {
            loop {
                if drawing.changed().await.is_err() {
                    return;
                }
                if !*drawing.borrow_and_update() {
                    stop_hover(&watch_app, true).await;
                }
            }
        })
        .abort_handle()
}

async fn hover_track(app: App, args: HoverTrackArgs) -> Result<(), RpcError> {
    handle_hover(&app, args.urn, args.preview, args.hard).await;
    Ok(())
}

pub(crate) async fn handle_hover(app: &App, urn: Option<String>, preview: bool, hard: bool) {
    let Some(urn) = urn.filter(|u| !u.trim().is_empty()) else {
        stop_hover(app, hard).await;
        return;
    };
    if !app.drawing() || urn.starts_with(LOCAL_PREFIX) {
        return;
    }
    let Some(track) = read_track(app.store(), &urn) else {
        return;
    };
    if track.is_locked() {
        return;
    }
    preload_hover_track(app.state::<Cache>(), app.store(), &urn);
    if !preview {
        return;
    }
    let controller = app.state::<HoverController>().clone();
    let app_bg = app.clone();
    let urn_bg = urn.clone();
    let handle = app
        .runtime()
        .spawn(async move {
            tokio::time::sleep(HOVER_DEBOUNCE).await;
            if !app_bg.drawing() || !can_hover_preview(&app_bg, &urn_bg) {
                return;
            }
            let Some(track) = read_track(app_bg.store(), &urn_bg) else {
                return;
            };
            if track.is_locked() {
                return;
            }
            let (start_ms, end_ms) = hover_window(&track);
            let storage_quality = track
                .scd_meta
                .as_ref()
                .and_then(|m| m.storage_quality)
                .and_then(|q| serde_json::to_value(q).ok())
                .and_then(|v| v.as_str().and_then(PlaybackQuality::parse));
            let _ = app_bg
                .dispatch_args(
                    "preview.play",
                    PlayerPreviewPlay {
                        urn: urn_bg,
                        kind: PlayerPreviewKind::Hover,
                        start_ms,
                        end_ms: Some(end_ms),
                        fade_in_ms: Some(200),
                        crossfade_ms: 0,
                        ask: Ask {
                            duration_ms: Some(u64::from(
                                track.full_duration.unwrap_or(track.duration),
                            )),
                            storage_quality,
                            quality: None,
                        },
                    },
                )
                .await;
        })
        .abort_handle();
    controller.set_task(Some(handle));
}

pub(crate) async fn stop_hover(app: &App, hard: bool) {
    app.state::<HoverController>().set_task(None);
    let fade_ms = if hard { 0 } else { 500 };
    let _ = app
        .dispatch_args(
            "preview.stop",
            PlayerPreviewStop {
                fade_ms,
                kind: Some(PlayerPreviewKind::Hover),
            },
        )
        .await;
}

fn can_hover_preview(app: &App, urn: &str) -> bool {
    let now = app.store().get(NOW_KEY);
    let current = now
        .as_ref()
        .and_then(|s| s.value.get("track"))
        .and_then(Value::as_str);
    let playing = now
        .as_ref()
        .and_then(|s| s.value.get("playing"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if current == Some(urn) {
        return false;
    }
    if playing
        && !app
            .state::<SettingsHandle>()
            .read(|s| s.hover_preview_during_playback)
    {
        return false;
    }
    true
}

fn hover_window(track: &Track) -> (u64, u64) {
    let duration_ms = u64::from(track.full_duration.unwrap_or(track.duration));
    let start_ms = if let Some(hl) = track.highlight.as_ref() {
        u64::from(hl.start_ms)
    } else if duration_ms > 0 {
        let base = ((duration_ms as f64) * 0.35).round() as u64;
        if duration_ms > HOVER_WINDOW_MS {
            base.min(duration_ms.saturating_sub(HOVER_WINDOW_MS))
        } else {
            0
        }
    } else {
        0
    };
    let end_ms = if duration_ms > 0 {
        (start_ms + HOVER_WINDOW_MS).min(duration_ms)
    } else {
        start_ms + HOVER_WINDOW_MS
    };
    (start_ms, end_ms)
}

fn read_track(store: &Store, urn: &str) -> Option<Track> {
    let slice = store.get(&format!("track:{urn}"))?;
    serde_json::from_value((*slice.value).clone()).ok()
}
