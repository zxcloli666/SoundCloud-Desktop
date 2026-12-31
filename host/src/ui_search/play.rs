use sc_app::{App, Store};
use sc_library::{Library, ListKey, SearchView};
use sc_player::{NOW_KEY, Player};
use sc_rpc::RpcError;

use super::args::{
    SearchHoverArgs, SearchPlayArtistArgs, SearchPlayCollectionArgs, SearchPlaySource,
    SearchPlayTrackArgs,
};
use super::build::active_query;
use super::display::read_search_state;
use super::types::SearchCollectionKind;

pub async fn play_track(app: App, args: SearchPlayTrackArgs) -> Result<bool, RpcError> {
    crate::ui_hover::stop_hover(&app, true).await;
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
    crate::ui_hover::stop_hover(&app, true).await;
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
    crate::ui_hover::stop_hover(&app, true).await;
    let search = read_search_state(app.store());
    let (q, _) = active_query(&search);
    let library = app.state::<Library>().clone();
    if !q.is_empty() {
        library.remember_search(&q);
    }
    Ok(library.play_artist(&args.id, None).await)
}

pub async fn hover(app: App, args: SearchHoverArgs) -> Result<(), RpcError> {
    let controller = app.state::<super::SearchController>();
    if let Some(urn) = args.urn.filter(|u| !u.trim().is_empty()) {
        let search = read_search_state(app.store());
        let revision = {
            let mut state = controller.lock_state();
            state.cancel_hover();
            if !state.mounted
                || search.prefs.view == SearchView::Moments
                || search.typed.text.trim() != search.typed.settled.trim()
            {
                return Ok(());
            }
            state.hover_revision
        };
        let task = crate::ui_hover::schedule_hover(&app, urn, true);
        let mut state = controller.lock_state();
        if state.mounted && state.hover_revision == revision {
            state.hover_task = task;
        } else if let Some(task) = task {
            task.cancel();
        }
    } else if controller.is_mounted() {
        controller.lock_state().cancel_hover();
    }
    Ok(())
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
