use std::time::Duration;

use sc_app::App;
use sc_cache::Ask;
use sc_palette::Palette;
use sc_player::{PREVIEW_KEY, PlayerPreviewKind, PlayerPreviewPlay};
use sc_video::VideoUrlArgs;
use sc_waveform::Waveform;
use serde::Serialize;
use serde_json::Value;
use tokio::task::AbortHandle;

use super::build::RawMoment;
use super::controller::MomentsController;

const FAILED_SKIP_DELAY: Duration = Duration::from_millis(1200);
const FULL_WAVEFORM_BARS: usize = 240;

pub(crate) fn spawn_waveform(
    controller: &MomentsController,
    app: &App,
    urn: String,
    url: String,
) -> AbortHandle {
    let this = controller.clone();
    let app_bg = app.clone();
    app.runtime()
        .spawn(async move {
            let wf = app_bg.state::<Waveform>().clone();
            if let Some(wf_bars) = wf.bars(&url, FULL_WAVEFORM_BARS).await {
                let bars: Vec<f32> = wf_bars.bars.into_iter().map(|v| v as f32).collect();
                this.finish_waveform(&app_bg, urn, bars);
            }
        })
        .abort_handle()
}

pub(crate) fn spawn_tint(
    controller: &MomentsController,
    app: &App,
    urn: String,
    url: String,
) -> AbortHandle {
    let this = controller.clone();
    let app_bg = app.clone();
    app.runtime()
        .spawn(async move {
            let palette = app_bg.state::<Palette>().clone();
            if let Some(cover) = palette.cover(&url).await {
                let a = cover.tint_primary;
                let b = cover.tint_secondary;
                let colors = [
                    format!("rgb({} {} {})", a[0], a[1], a[2]),
                    format!("rgb({} {} {})", b[0], b[1], b[2]),
                ];
                this.finish_tint(&app_bg, urn, colors);
            }
        })
        .abort_handle()
}

pub(crate) fn spawn_play(
    controller: &MomentsController,
    app: &App,
    item: RawMoment,
    crossfade_ms: u64,
    next_videos: Vec<String>,
) -> AbortHandle {
    let this = controller.clone();
    let app_bg = app.clone();
    app.runtime()
        .spawn(async move {
            let res = app_bg
                .dispatch_args(
                    "preview.play",
                    PlayerPreviewPlay {
                        urn: item.urn.clone(),
                        kind: PlayerPreviewKind::Moment,
                        start_ms: item.start_ms,
                        end_ms: Some(item.start_ms + item.length_ms),
                        fade_in_ms: Some(300),
                        crossfade_ms,
                        ask: Ask {
                            duration_ms: Some(item.duration_ms),
                            storage_quality: None,
                            quality: None,
                        },
                    },
                )
                .await;
            if res.is_ok() {
                this.finish_loading(&app_bg, &item.urn);
                for url in next_videos {
                    let _ = app_bg
                        .dispatch_args("video.ahead", VideoUrlArgs { url })
                        .await;
                }
            } else {
                this.mark_failed(&app_bg, item.urn.clone());
                let skip_this = this.clone();
                let skip_app = app_bg.clone();
                let failed_urn = item.urn.clone();
                let skip_task = app_bg
                    .runtime()
                    .spawn(async move {
                        tokio::time::sleep(FAILED_SKIP_DELAY).await;
                        if skip_this.still_on(&failed_urn) {
                            skip_this.step(&skip_app, 1, false);
                        }
                    })
                    .abort_handle();
                this.set_fail_task(Some(skip_task));
            }
        })
        .abort_handle()
}

pub(crate) fn current_share(app: &App, item: &RawMoment) -> f64 {
    if item.length_ms == 0 {
        return 0.0;
    }
    let Some(slice) = app.store().get(PREVIEW_KEY) else {
        return 0.0;
    };
    if slice.value.get("urn").and_then(Value::as_str) != Some(item.urn.as_str()) {
        return 0.0;
    }
    let pos = slice
        .value
        .get("pos")
        .and_then(Value::as_u64)
        .unwrap_or(0)
        .saturating_sub(item.start_ms);
    (pos as f64 / item.length_ms as f64).clamp(0.0, 1.0)
}

pub(crate) fn dispatch_bg<A: Serialize + Send + 'static>(app: &App, rpc: &'static str, args: A) {
    let app_bg = app.clone();
    app.runtime().spawn(async move {
        let _ = app_bg.dispatch_args(rpc, args).await;
    });
}
