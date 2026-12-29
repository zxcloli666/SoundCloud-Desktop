mod controller;

use std::sync::Arc;
use std::time::Duration;

use sc_app::{App, Builder, Store};
use sc_cache::Cache;
use sc_model::Track;
use sc_player::{NOW_KEY, PlayerPreviewKind, PlayerPreviewPlay, PlayerPreviewStop};
use sc_rpc::RpcError;
use sc_settings::SettingsHandle;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::task::AbortHandle;
use ts_rs::TS;

use self::controller::HoverController;
pub(crate) use self::controller::HoverTask;
use crate::track_ask::track_ask;
use crate::ui_collection::save::preload_hover_track;

const HOVER_DEBOUNCE: Duration = Duration::from_millis(1000);
const HOVER_WINDOW_MS: u64 = 15_000;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct HoverTrackArgs {
    pub urn: Option<String>,
    #[serde(default)]
    pub preview: bool,
    #[serde(default)]
    pub hard: bool,
}

pub(crate) fn register(app: &mut Builder) {
    app.provide(Arc::new(HoverController::default()));
    app.method("ui.hover_track", hover_track);
}

pub(crate) fn bind(app: &App) -> AbortHandle {
    let watch_app = app.clone();
    let controller = app.state::<Arc<HoverController>>().clone();
    let mut drawing = app.watch_drawing();
    app.runtime()
        .spawn(async move {
            loop {
                tokio::select! {
                    changed = drawing.changed() => {
                        if changed.is_err() { return; }
                        if !*drawing.borrow_and_update() {
                            stop_hover(&watch_app, true).await;
                        }
                    }
                    _ = controller.stop.notified() => {
                        let _guard = controller.dispatch.lock().await;
                        if let Some(hard) = controller.take_stop() {
                            end_preview(&watch_app, hard).await;
                        }
                    }
                }
            }
        })
        .abort_handle()
}

async fn hover_track(app: App, args: HoverTrackArgs) -> Result<(), RpcError> {
    if let Some(urn) = args.urn.filter(|u| !u.trim().is_empty()) {
        schedule_hover(&app, urn, args.preview);
    } else {
        stop_hover(&app, args.hard).await;
    }
    Ok(())
}

fn hover_enabled(drawing: bool, urn: &str) -> bool {
    drawing && !sc_local::is_local_urn(urn)
}

pub(crate) fn schedule_hover(app: &App, urn: String, preview: bool) -> Option<HoverTask> {
    if !hover_enabled(app.drawing(), &urn) {
        return None;
    }
    read_track(app.store(), &urn)?;
    preload_hover_track(app.state::<Cache>(), app.store(), &urn);
    if !preview {
        return None;
    }
    let controller = app.state::<Arc<HoverController>>();
    let app_bg = app.clone();
    let urn_bg = urn;
    let handle = app
        .runtime()
        .spawn(async move {
            tokio::time::sleep(HOVER_DEBOUNCE).await;
            if !hover_enabled(app_bg.drawing(), &urn_bg) || !can_hover_preview(&app_bg, &urn_bg) {
                return;
            }
            let Some(track) = read_track(app_bg.store(), &urn_bg) else {
                return;
            };
            let (start_ms, end_ms) = hover_window(&track);
            let controller = app_bg.state::<Arc<HoverController>>();
            let _guard = controller.dispatch.lock().await;
            if !app_bg.drawing()
                || !can_hover_preview(&app_bg, &urn_bg)
                || !controller.begin_preview()
            {
                return;
            }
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
                        ask: track_ask(&track),
                    },
                )
                .await;
        })
        .abort_handle();
    Some(controller.replace(handle))
}

pub(crate) async fn stop_hover(app: &App, hard: bool) {
    let controller = app.state::<Arc<HoverController>>();
    controller.clear(hard);
    let _guard = controller.dispatch.lock().await;
    if let Some(hard) = controller.take_stop() {
        end_preview(app, hard).await;
    }
}

async fn end_preview(app: &App, hard: bool) {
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

#[cfg(test)]
mod tests {
    use super::hover_enabled;

    #[test]
    fn local_tracks_never_start_hover_or_preload() {
        let local = sc_local::local_urn("1");
        assert!(!hover_enabled(true, &local));
        assert!(!hover_enabled(false, &local));
        assert!(!hover_enabled(false, "soundcloud:tracks:1"));
        assert!(hover_enabled(true, "soundcloud:tracks:1"));
    }
}
