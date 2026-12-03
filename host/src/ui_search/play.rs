use std::time::Duration;

use sc_app::{App, Store};
use sc_library::{Library, ListKey, SearchView};
use sc_player::{NOW_KEY, Player};
use sc_rpc::RpcError;
use sc_settings::SettingsHandle;
use serde_json::{Value, json};

use super::args::{
    SearchHoverArgs, SearchPlayArtistArgs, SearchPlayCollectionArgs, SearchPlaySource,
    SearchPlayTrackArgs,
};
use super::build::active_query;
use super::controller::SearchController;
use super::display::{moment_window, read_search_state, read_track_raw};
use super::types::SearchCollectionKind;

const HOVER_DEBOUNCE: Duration = Duration::from_millis(1000);
const HOVER_WINDOW_MS: u64 = 15_000;

pub async fn play_track(app: App, args: SearchPlayTrackArgs) -> Result<bool, RpcError> {
    stop_hover(&app, 0).await;
    let player = app.state::<Player>().clone();
    if current_track_urn(app.store()).as_deref() == Some(args.urn.as_str()) {
        player.toggle();
        return Ok(true);
    }
    let search = read_search_state(app.store());
    let (q, searching) = active_query(&search);
    if !searching {
        return Ok(false);
    }
    let library = app.state::<Library>().clone();
    library.remember_search(&q);
    let key = match args.source {
        SearchPlaySource::Tracks => ListKey::SearchTracks {
            mode: search.prefs.mode,
            q,
            user: None,
        },
        SearchPlaySource::Lyrics => ListKey::SearchLyrics { q },
        SearchPlaySource::Moments => ListKey::SearchWave {
            mode: search.prefs.mode,
            q,
        },
    };
    Ok(library.play(&key, Some(&args.urn), false).await)
}

pub async fn play_collection(app: App, args: SearchPlayCollectionArgs) -> Result<bool, RpcError> {
    stop_hover(&app, 0).await;
    let search = read_search_state(app.store());
    let (q, _) = active_query(&search);
    let library = app.state::<Library>().clone();
    if !q.is_empty() {
        library.remember_search(&q);
    }
    let key = match args.kind {
        SearchCollectionKind::Album => ListKey::Album { id: args.id },
        SearchCollectionKind::Playlist => ListKey::PlaylistTracks { urn: args.id },
    };
    Ok(library.play(&key, None, false).await)
}

pub async fn play_artist(app: App, args: SearchPlayArtistArgs) -> Result<bool, RpcError> {
    stop_hover(&app, 0).await;
    let search = read_search_state(app.store());
    let (q, _) = active_query(&search);
    let library = app.state::<Library>().clone();
    if !q.is_empty() {
        library.remember_search(&q);
    }
    Ok(library.play_artist(&args.id, None).await)
}

pub async fn hover(app: App, args: SearchHoverArgs) -> Result<(), RpcError> {
    let controller = app.state::<SearchController>().clone();
    let Some(urn) = args.urn.filter(|u| !u.trim().is_empty()) else {
        controller.set_hover_task(None);
        let _ = app
            .dispatch("preview.stop", json!({ "fadeMs": 500, "kind": "hover" }))
            .await;
        return Ok(());
    };
    let search = read_search_state(app.store());
    if search.prefs.view == SearchView::Moments {
        return Ok(());
    }
    if app.state::<SettingsHandle>().read(|s| s.hover_preload)
        && let Some(track) = read_track_raw(app.store(), &urn)
        && !track.is_locked()
    {
        let _ = app
            .dispatch(
                "cache.preload",
                json!({
                    "urn": urn,
                    "durationMs": track.duration,
                    "storageQuality": null,
                    "quality": null,
                }),
            )
            .await;
    }
    let app_clone = app.clone();
    let task = app.runtime().spawn(async move {
        tokio::time::sleep(HOVER_DEBOUNCE).await;
        if !can_hover_preview(&app_clone, &urn) {
            return;
        }
        let Some(track) = read_track_raw(app_clone.store(), &urn) else {
            return;
        };
        if track.is_locked() {
            return;
        }
        let hl_start = track.highlight.as_ref().map(|h| u64::from(h.start_ms));
        let hl_len = track.highlight.as_ref().map(|h| u64::from(h.length_ms));
        let duration_ms = u64::from(track.duration);
        let (start_ms, _) = moment_window(duration_ms, hl_start, hl_len);
        let end_ms = if duration_ms > 0 {
            (start_ms + HOVER_WINDOW_MS).min(duration_ms)
        } else {
            start_ms + HOVER_WINDOW_MS
        };
        let _ = app_clone
            .dispatch(
                "preview.play",
                json!({
                    "urn": urn,
                    "kind": "hover",
                    "startMs": start_ms,
                    "endMs": end_ms,
                    "fadeInMs": 200,
                    "crossfadeMs": 0,
                    "durationMs": track.duration,
                    "storageQuality": null,
                    "quality": null,
                }),
            )
            .await;
    });
    controller.set_hover_task(Some(task.abort_handle()));
    Ok(())
}

async fn stop_hover(app: &App, fade_ms: u64) {
    app.state::<SearchController>().set_hover_task(None);
    let _ = app
        .dispatch(
            "preview.stop",
            json!({ "fadeMs": fade_ms, "kind": "hover" }),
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

fn current_track_urn(store: &Store) -> Option<String> {
    store
        .get(NOW_KEY)?
        .value
        .get("track")?
        .as_str()
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}
