use std::collections::HashSet;

use sc_app::Store;
use sc_library::{ListKey, SearchState, SearchView};

use super::build::active_query;
use super::display::{read_list_snap, read_moment_item};
use super::types::{SearchMomentItem, SearchMomentsStatus, SearchMomentsView};

const TAIL_COVERS: usize = 5;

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

pub(crate) fn start_index_for(store: &Store, search: &SearchState) -> usize {
    let Some(from) = search.from.as_deref() else {
        return 0;
    };
    let view = build_moments_view(store, search, 0, false);
    view.tracks.iter().position(|t| t.urn == from).unwrap_or(0)
}
