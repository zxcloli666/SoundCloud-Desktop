use sc_app::App;
use sc_cache::Ask;
use sc_library::{Library, ListKey, SearchState, SearchView};
use sc_player::{
    PREVIEW_KEY, Player, PlayerPreviewKind, PlayerPreviewPause, PlayerPreviewPlay,
    PlayerPreviewStop,
};
use sc_rpc::RpcError;
use sc_video::VideoUrlArgs;
use serde_json::Value;

use crate::ui_shell::{ToastTone, push_toast};

use super::args::{SearchMomentsStepArgs, SearchUrnArgs};
use super::build::active_query;
use super::controller::SearchController;
use super::display::{first_video_url, read_moment_item, read_search_state, read_track_raw};
pub use super::moments_build::build_moments_view;
pub(crate) use super::moments_build::start_index_for;
use super::types::{SearchMomentItem, SearchMomentsView};

const REFILL_AT: usize = 3;

pub async fn moments_step(app: App, args: SearchMomentsStepArgs) -> Result<(), RpcError> {
    let controller = app.state::<SearchController>().clone();
    let Some((next_idx, view)) = controller.step_moments(app.store(), args.delta) else {
        return Ok(());
    };
    let search = read_search_state(app.store());
    if app.drawing() {
        controller.push_all(app.store(), &search);
    }
    maybe_refill(&app, &search, &view, next_idx);

    if let Some(item) = view.tracks.get(next_idx) {
        controller.set_moment_task(None);
        controller.set_played_moment(Some(item.urn.clone()));
        play_moment_item(&app, item).await;
        if app.drawing()
            && let Some(url) = view
                .tracks
                .get(next_idx + 1)
                .and_then(|next| first_video_url(app.store(), &next.urn))
        {
            let _ = app.dispatch_args("video.ahead", VideoUrlArgs { url }).await;
        }
    } else {
        controller.set_moment_task(None);
        controller.set_played_moment(None);
        stop_moment_preview(&app, 280).await;
    }
    Ok(())
}

pub(crate) fn on_preview_ended(app: &App, controller: &SearchController, urn: &str) {
    let search = read_search_state(app.store());
    if search.prefs.view != SearchView::Moments || !controller.still_on_moment(urn) {
        return;
    }
    let Some((next_idx, view)) = controller.step_moments(app.store(), 1) else {
        let rt = app.runtime().clone();
        let app = app.clone();
        let task = rt.spawn(async move {
            let _ = app
                .dispatch_args("preview.pause", PlayerPreviewPause { paused: true })
                .await;
        });
        controller.set_moment_task(Some(task.abort_handle()));
        return;
    };
    if app.drawing() {
        controller.push_all(app.store(), &search);
    }
    maybe_refill(app, &search, &view, next_idx);
    let next_item = view.tracks.get(next_idx).cloned();
    let next_video = next_item.as_ref().and_then(|_| {
        view.tracks
            .get(next_idx + 1)
            .and_then(|next| first_video_url(app.store(), &next.urn))
    });
    controller.set_played_moment(next_item.as_ref().map(|item| item.urn.clone()));
    let rt = app.runtime().clone();
    let app = app.clone();
    let task = rt.spawn(async move {
        if let Some(item) = next_item {
            play_moment_item(&app, &item).await;
            if app.drawing()
                && let Some(url) = next_video
            {
                let _ = app.dispatch_args("video.ahead", VideoUrlArgs { url }).await;
            }
        } else {
            stop_moment_preview(&app, 280).await;
        }
    });
    controller.set_moment_task(Some(task.abort_handle()));
}

fn maybe_refill(app: &App, search: &SearchState, view: &SearchMomentsView, next_idx: usize) {
    if view.tracks.len().saturating_sub(next_idx + 1) >= REFILL_AT {
        return;
    }
    let library = app.state::<Library>();
    let (q, searching) = active_query(search);
    if searching {
        library.more(&ListKey::SearchWave {
            mode: search.prefs.mode,
            q: q.clone(),
        });
        library.more(&ListKey::SearchTracks {
            mode: search.prefs.mode,
            q,
            user: None,
        });
    }
}

pub async fn moments_toggle(app: App, _: ()) -> Result<(), RpcError> {
    let phase = app.store().get(PREVIEW_KEY).and_then(|s| {
        s.value
            .get("phase")
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    if matches!(phase.as_deref(), Some("playing" | "paused")) {
        let paused = phase.as_deref() == Some("playing");
        let _ = app
            .dispatch_args("preview.pause", PlayerPreviewPause { paused })
            .await;
        return Ok(());
    }
    let search = read_search_state(app.store());
    let controller = app.state::<SearchController>();
    let (idx, wave) = controller.moments_position();
    let view = build_moments_view(app.store(), &search, idx, wave);
    if let Some(item) = view.tracks.get(view.index) {
        controller.set_played_moment(Some(item.urn.clone()));
        play_moment_item(&app, item).await;
    }
    Ok(())
}

pub async fn moments_listen_full(app: App, args: SearchUrnArgs) -> Result<bool, RpcError> {
    app.state::<SearchController>().set_moment_task(None);
    let _ = app
        .dispatch_args(
            "preview.stop",
            PlayerPreviewStop {
                fade_ms: 0,
                kind: Some(PlayerPreviewKind::Moment),
            },
        )
        .await;
    let Some(track) = read_track_raw(app.store(), &args.urn) else {
        return Ok(false);
    };
    if track.is_locked() {
        return Ok(false);
    }
    let start_ms = read_moment_item(app.store(), &args.urn)
        .map(|m| m.start_ms)
        .unwrap_or(0);
    app.state::<Player>()
        .play_at(track, start_ms as f64 / 1000.0);
    Ok(true)
}

pub async fn moments_continue_wave(app: App, _: ()) -> Result<(), RpcError> {
    let controller = app.state::<SearchController>().clone();
    if controller.enable_wave() {
        controller.sync(&app);
    }
    Ok(())
}

pub(crate) fn spawn_moment_sync(
    controller: &SearchController,
    app: &App,
    search: &SearchState,
    moments: Option<&SearchMomentsView>,
) {
    let active = moments
        .filter(|_| search.prefs.view == SearchView::Moments)
        .and_then(|m| {
            let cur = m.tracks.get(m.index)?.clone();
            let next_video = m
                .tracks
                .get(m.index + 1)
                .and_then(|next| first_video_url(app.store(), &next.urn));
            Some((cur, next_video))
        });
    let next_urn = active.as_ref().map(|(item, _)| item.urn.clone());
    let Some(transition) = controller.take_moment_transition(next_urn) else {
        return;
    };
    controller.set_moment_task(None);
    let rt = app.runtime().clone();
    let app = app.clone();
    let task = rt.spawn(async move {
        if transition.is_some()
            && let Some((item, next_video)) = active
        {
            play_moment_item(&app, &item).await;
            if app.drawing()
                && let Some(url) = next_video
            {
                let _ = app.dispatch_args("video.ahead", VideoUrlArgs { url }).await;
            }
        } else {
            stop_moment_preview(&app, 220).await;
        }
    });
    controller.set_moment_task(Some(task.abort_handle()));
}

pub(crate) async fn play_moment_item(app: &App, item: &SearchMomentItem) {
    let args = PlayerPreviewPlay {
        urn: item.urn.clone(),
        kind: PlayerPreviewKind::Moment,
        start_ms: item.start_ms,
        end_ms: Some(item.end_ms),
        fade_in_ms: Some(220),
        crossfade_ms: 180,
        ask: Ask {
            duration_ms: Some(item.duration_ms),
            storage_quality: None,
            quality: None,
        },
    };
    if app.dispatch_args("preview.play", args).await.is_err() {
        push_toast(app, ToastTone::Bad, "moments.play_failed", None);
    }
}

pub(crate) async fn stop_moment_preview(app: &App, fade_ms: u64) {
    let _ = app
        .dispatch_args(
            "preview.stop",
            PlayerPreviewStop {
                fade_ms,
                kind: Some(PlayerPreviewKind::Moment),
            },
        )
        .await;
}
