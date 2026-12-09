use std::future::Future;

use sc_app::{App, Store};
use sc_cache::Ask;
use sc_library::{Library, ListKey, SearchState, SearchView};
use sc_player::{
    PREVIEW_KEY, Player, PlayerPreviewKind, PlayerPreviewPause, PlayerPreviewPlay,
    PlayerPreviewStop,
};
use sc_rpc::RpcError;
use sc_video::VideoUrlArgs;
use serde_json::Value;
use tokio::task::JoinHandle;

use crate::ui_shell::{ToastTone, push_toast};

use super::args::{SearchMomentsStepArgs, SearchUrnArgs};
use super::build::active_query;
use super::controller::{SearchController, push_all_locked};
use super::display::{first_video_url, read_moment_item, read_search_state, read_track_raw};
pub use super::moments_build::build_moments_view;
pub(crate) use super::moments_build::start_index_for;
use super::state::State;
use super::types::{SearchMomentItem, SearchMomentsView};

const REFILL_AT: usize = 3;

pub async fn moments_step(app: App, args: SearchMomentsStepArgs) -> Result<(), RpcError> {
    let controller = app.state::<SearchController>().clone();
    let handle = {
        let mut g = controller.lock_state();
        let search = read_search_state(app.store());
        advance(&app, &mut g, &search, args.delta)
    };
    if let Some(handle) = handle {
        let _ = handle.await;
    }
    Ok(())
}

pub(crate) fn on_preview_ended(app: &App, controller: &SearchController, urn: &str) {
    let mut g = controller.lock_state();
    let search = read_search_state(app.store());
    if search.prefs.view != SearchView::Moments
        || !g.mounted
        || g.played_moment.as_deref() != Some(urn)
    {
        return;
    }
    if advance(app, &mut g, &search, 1).is_none() {
        spawn_task(&mut g, app, async move |app| {
            let _ = app
                .dispatch_args("preview.pause", PlayerPreviewPause { paused: true })
                .await;
        });
    }
}

fn advance(app: &App, g: &mut State, search: &SearchState, delta: i32) -> Option<JoinHandle<()>> {
    if !g.mounted {
        return None;
    }
    let store = app.store();
    let (next_idx, view) = step_moments_locked(g, store, search, delta)?;
    if app.drawing() {
        push_all_locked(g, store, search);
    }
    maybe_refill(app, search, &view, next_idx);
    let Some(item) = view.tracks.get(next_idx).cloned() else {
        g.played_moment = None;
        return Some(spawn_task(g, app, async move |app| {
            stop_moment_preview(&app, 280).await;
        }));
    };
    let next_video = view
        .tracks
        .get(next_idx + 1)
        .and_then(|next| first_video_url(store, &next.urn));
    g.played_moment = Some(item.urn.clone());
    Some(spawn_task(g, app, async move |app| {
        play_moment_item(&app, &item).await;
        if app.drawing()
            && let Some(url) = next_video
        {
            let _ = app.dispatch_args("video.ahead", VideoUrlArgs { url }).await;
        }
    }))
}

pub(super) fn step_moments_locked(
    g: &mut State,
    store: &Store,
    search: &SearchState,
    delta: i32,
) -> Option<(usize, SearchMomentsView)> {
    let view = build_moments_view(store, search, g.moments_index, g.wave_continued);
    let max_idx = if view.tail {
        view.tracks.len()
    } else {
        view.tracks.len().saturating_sub(1)
    };
    let target = (g.moments_index as i64 + i64::from(delta)).clamp(0, max_idx as i64) as usize;
    if target == g.moments_index {
        return None;
    }
    g.moments_index = target;
    Some((
        target,
        build_moments_view(store, search, target, g.wave_continued),
    ))
}

fn spawn_task<F>(g: &mut State, app: &App, task: impl FnOnce(App) -> F) -> JoinHandle<()>
where
    F: Future<Output = ()> + Send + 'static,
{
    let handle = app.runtime().spawn(task(app.clone()));
    if let Some(prev) = g.moment_task.replace(handle.abort_handle()) {
        prev.abort();
    }
    handle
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
    let Some(item) = view.tracks.get(view.index).cloned() else {
        return Ok(());
    };
    let handle = {
        let mut g = controller.lock_state();
        if !g.mounted {
            return Ok(());
        }
        g.played_moment = Some(item.urn.clone());
        spawn_task(&mut g, &app, async move |app| {
            play_moment_item(&app, &item).await;
        })
    };
    let _ = handle.await;
    Ok(())
}

pub async fn moments_listen_full(app: App, args: SearchUrnArgs) -> Result<bool, RpcError> {
    app.state::<SearchController>().abort_moment_task();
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

pub(super) fn sync_moment_locked(
    g: &mut State,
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
    let active = active.filter(|_| g.mounted);
    if let Some((item, _)) = &active
        && g.played_moment.as_deref() == Some(item.urn.as_str())
    {
        return;
    }
    let Some((item, next_video)) = active else {
        if g.played_moment.take().is_none() {
            return;
        }
        spawn_task(g, app, async move |app| {
            stop_moment_preview(&app, 220).await;
        });
        return;
    };
    g.played_moment = Some(item.urn.clone());
    spawn_task(g, app, async move |app| {
        play_moment_item(&app, &item).await;
        if app.drawing()
            && let Some(url) = next_video
        {
            let _ = app.dispatch_args("video.ahead", VideoUrlArgs { url }).await;
        }
    });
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
