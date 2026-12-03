use std::collections::HashSet;

use sc_app::{App, Store};
use sc_library::{Library, ListKey, SearchState, SearchView};
use sc_player::{PREVIEW_KEY, Player};
use sc_rpc::RpcError;
use serde_json::{Value, json};

use super::args::{SearchMomentsStepArgs, SearchUrnArgs};
use super::build::active_query;
use super::controller::SearchController;
use super::display::{
    first_video_url, read_list_snap, read_moment_item, read_search_state, read_track_raw,
};
use super::types::{SearchMomentItem, SearchMomentsStatus, SearchMomentsView};

const TAIL_COVERS: usize = 5;
const REFILL_AT: usize = 3;

pub fn build_moments_view(
    store: &Store,
    state: &SearchState,
    index: usize,
    wave_continued: bool,
) -> SearchMomentsView {
    let (query, searching) = active_query(state);
    let mode = state.prefs.mode;
    if !searching || state.prefs.view != SearchView::Moments {
        return SearchMomentsView {
            query,
            mode,
            ..Default::default()
        };
    }
    let tracks_key = ListKey::SearchTracks {
        mode,
        q: query.clone(),
        user: None,
    };
    let tracks_list = read_list_snap(store, &tracks_key);
    let loaded = tracks_list.loaded;
    let mut seen = HashSet::new();
    let mut found: Vec<SearchMomentItem> = Vec::new();
    for urn in &tracks_list.items {
        if seen.insert(urn.clone())
            && let Some(item) = read_moment_item(store, urn)
        {
            found.push(item);
        }
    }
    let tail_covers: Vec<Option<String>> = found
        .iter()
        .take(TAIL_COVERS)
        .map(|t| t.cover_raw.clone())
        .collect();

    let mut tracks = found;
    let mut wave_busy = false;
    let mut wave_count = 0usize;
    if wave_continued {
        let wave_key = ListKey::SearchWave {
            mode,
            q: query.clone(),
        };
        let wave_list = read_list_snap(store, &wave_key);
        wave_busy = wave_list.loading || wave_list.loading_more;
        for urn in &wave_list.items {
            if seen.insert(urn.clone())
                && let Some(item) = read_moment_item(store, urn)
            {
                tracks.push(item);
                wave_count += 1;
            }
        }
    }

    let status = if !tracks.is_empty() {
        SearchMomentsStatus::Ready
    } else if tracks_list.loading || !loaded {
        SearchMomentsStatus::Loading
    } else {
        SearchMomentsStatus::Empty
    };
    let tail = status == SearchMomentsStatus::Ready && !tracks_list.more && wave_count == 0;
    let max_idx = if tail {
        tracks.len()
    } else {
        tracks.len().saturating_sub(1)
    };
    let clamped = index.min(max_idx);
    let active_cover = tracks
        .get(clamped)
        .or_else(|| tracks.first())
        .and_then(|t| t.cover_raw.clone());

    SearchMomentsView {
        query,
        mode,
        status,
        tracks,
        index: clamped,
        tail,
        wave_busy,
        tail_covers,
        active_cover,
    }
}

pub async fn moments_step(app: App, args: SearchMomentsStepArgs) -> Result<(), RpcError> {
    let controller = app.state::<SearchController>().clone();
    let Some((next_idx, view)) = controller.step_moments(app.store(), args.delta) else {
        return Ok(());
    };
    let search = read_search_state(app.store());
    controller.push_all(app.store(), &search);

    if view.tracks.len().saturating_sub(next_idx + 1) < REFILL_AT {
        let library = app.state::<Library>();
        let (q, searching) = active_query(&search);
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

    if let Some(item) = view.tracks.get(next_idx) {
        controller.set_moment_task(None);
        controller.set_played_moment(Some(item.urn.clone()));
        play_moment_item(&app, item).await;
        if let Some(url) = view
            .tracks
            .get(next_idx + 1)
            .and_then(|next| first_video_url(app.store(), &next.urn))
        {
            let _ = app.dispatch("video.ahead", json!({ "url": url })).await;
        }
    } else {
        controller.set_moment_task(None);
        controller.set_played_moment(None);
        stop_moment_preview(&app, 280).await;
    }
    Ok(())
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
            .dispatch("preview.pause", json!({ "paused": paused }))
            .await;
        return Ok(());
    }
    let search = read_search_state(app.store());
    let controller = app.state::<SearchController>();
    let (idx, wave) = controller.moments_position();
    let view = build_moments_view(app.store(), &search, idx, wave);
    if let Some(item) = view.tracks.get(view.index) {
        play_moment_item(&app, item).await;
    }
    Ok(())
}

pub async fn moments_listen_full(app: App, args: SearchUrnArgs) -> Result<bool, RpcError> {
    app.state::<SearchController>().set_moment_task(None);
    let _ = app
        .dispatch("preview.stop", json!({ "fadeMs": 0, "kind": "moment" }))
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
            if let Some(url) = next_video {
                let _ = app.dispatch("video.ahead", json!({ "url": url })).await;
            }
        } else {
            stop_moment_preview(&app, 220).await;
        }
    });
    controller.set_moment_task(Some(task.abort_handle()));
}

pub(crate) fn start_index_for(store: &Store, search: &SearchState) -> usize {
    let Some(from) = search.from.as_deref() else {
        return 0;
    };
    let view = build_moments_view(store, search, 0, false);
    view.tracks.iter().position(|t| t.urn == from).unwrap_or(0)
}

pub(crate) async fn play_moment_item(app: &App, item: &SearchMomentItem) {
    let _ = app
        .dispatch(
            "preview.play",
            json!({
                "urn": item.urn,
                "kind": "moment",
                "startMs": item.start_ms,
                "endMs": item.end_ms,
                "fadeInMs": 220,
                "crossfadeMs": 180,
                "durationMs": item.duration_ms,
                "storageQuality": null,
                "quality": null,
            }),
        )
        .await;
}

pub(crate) async fn stop_moment_preview(app: &App, fade_ms: u64) {
    let _ = app
        .dispatch(
            "preview.stop",
            json!({ "fadeMs": fade_ms, "kind": "moment" }),
        )
        .await;
}
