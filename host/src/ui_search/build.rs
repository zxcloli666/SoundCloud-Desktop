use std::collections::HashSet;

use sc_app::Store;
use sc_library::{
    ListKey, MIN_QUERY, SearchLayout, SearchMode, SearchSource, SearchState, SearchView, StripKind,
    find_soundcloud_link,
};

use super::display::{genre_chips, read_list_snap, read_track_item};
use super::sections::{build_collections_view, build_lyrics_view, build_strips_view};
use super::types::{
    SearchCollectionsView, SearchHeaderView, SearchLinkView, SearchLyricsView, SearchResultKind,
    SearchStateView, SearchStripsView, SearchTrackItem, SearchTracksView,
};

const HISTORY_SHOWN: usize = 12;
const PREVIEW_COVERS: usize = 3;

pub struct BuiltSections {
    pub state: SearchStateView,
    pub tracks: SearchTracksView,
    pub lyrics: SearchLyricsView,
    pub strips: SearchStripsView,
    pub collections: SearchCollectionsView,
}

pub fn active_query(state: &SearchState) -> (String, bool) {
    let typed = state.typed.text.trim();
    let settled = state.typed.settled.trim();
    if find_soundcloud_link(settled).is_some() || find_soundcloud_link(typed).is_some() {
        return (settled.to_owned(), false);
    }
    let searching = settled.chars().count() >= MIN_QUERY;
    (settled.to_owned(), searching)
}

pub fn desired_lists(mounted: bool, state: &SearchState, wave_continued: bool) -> HashSet<ListKey> {
    let mut keys = HashSet::new();
    if !mounted {
        return keys;
    }
    let (q, searching) = active_query(state);
    if !searching {
        return keys;
    }
    let mode = state.prefs.mode;
    keys.insert(ListKey::SearchTracks {
        mode,
        q: q.clone(),
        user: None,
    });
    if state.prefs.view == SearchView::Moments {
        if wave_continued {
            keys.insert(ListKey::SearchWave { mode, q });
        }
        return keys;
    }
    match mode {
        SearchMode::Catalog => {
            keys.insert(ListKey::SearchLyrics { q: q.clone() });
            keys.insert(ListKey::SearchPlaylists {
                q: q.clone(),
                user: None,
            });
            for kind in [
                StripKind::Artists,
                StripKind::Users,
                StripKind::Playlists,
                StripKind::Albums,
            ] {
                keys.insert(strip_key(SearchSource::Catalog, kind, &q));
            }
        }
        SearchMode::Soundcloud => {
            for kind in [StripKind::Users, StripKind::Albums, StripKind::Playlists] {
                keys.insert(strip_key(SearchSource::Soundcloud, kind, &q));
            }
        }
        SearchMode::Vibe => {}
    }
    keys
}

pub fn build_header_view(
    store: &Store,
    state: &SearchState,
    kind: SearchResultKind,
    link: Option<SearchLinkView>,
) -> SearchHeaderView {
    let (query, searching) = active_query(state);
    let preview_covers = if searching {
        let key = ListKey::SearchTracks {
            mode: state.prefs.mode,
            q: query.clone(),
            user: None,
        };
        let list = read_list_snap(store, &key);
        list.items
            .iter()
            .take(PREVIEW_COVERS)
            .map(|urn| read_track_item(store, urn, None).cover_raw)
            .collect()
    } else {
        Vec::new()
    };
    let effective_kind = if state.prefs.mode == SearchMode::Catalog {
        kind
    } else {
        SearchResultKind::Tracks
    };
    SearchHeaderView {
        mode: state.prefs.mode,
        view: state.prefs.view,
        layout: state.prefs.layout,
        kind: effective_kind,
        query,
        searching,
        link,
        history: state.history.iter().take(HISTORY_SHOWN).cloned().collect(),
        genres: genre_chips(),
        preview_covers,
    }
}

pub fn build_sections(store: &Store, state: &SearchState, kind: SearchResultKind) -> BuiltSections {
    let (query, searching) = active_query(state);
    let mode = state.prefs.mode;
    let layout = state.prefs.layout;
    let effective_kind = if mode == SearchMode::Catalog {
        kind
    } else {
        SearchResultKind::Tracks
    };
    let tracks = build_tracks_view(store, mode, &query, layout, searching);
    let (lyrics, lyrics_loading) = build_lyrics_view(store, mode, &query, searching);
    let strips = build_strips_view(store, mode, &query, searching);
    let collections = build_collections_view(store, mode, &query, searching);

    let empty = if !searching {
        false
    } else {
        match mode {
            SearchMode::Catalog => {
                !tracks.loading
                    && !lyrics_loading
                    && !strips.loading
                    && tracks.error.is_none()
                    && !lyrics.error
                    && !strips.error
                    && tracks.tracks.is_empty()
                    && lyrics.hits.is_empty()
                    && strips.chips.is_empty()
            }
            SearchMode::Soundcloud => {
                !tracks.loading
                    && tracks.error.is_none()
                    && !strips.loading
                    && !strips.error
                    && tracks.tracks.is_empty()
                    && strips.sc_user_chips.is_empty()
                    && strips.sc_album_chips.is_empty()
                    && strips.sc_playlist_chips.is_empty()
            }
            SearchMode::Vibe => {
                !tracks.loading
                    && !tracks.vibe_slow
                    && tracks.error.is_none()
                    && tracks.tracks.is_empty()
            }
        }
    };

    BuiltSections {
        state: SearchStateView {
            mode,
            query,
            layout,
            kind: effective_kind,
            empty,
        },
        tracks,
        lyrics,
        strips,
        collections,
    }
}

fn build_tracks_view(
    store: &Store,
    mode: SearchMode,
    query: &str,
    layout: SearchLayout,
    searching: bool,
) -> SearchTracksView {
    if !searching {
        return SearchTracksView {
            mode,
            query: query.to_owned(),
            layout,
            ..Default::default()
        };
    }
    let key = ListKey::SearchTracks {
        mode,
        q: query.to_owned(),
        user: None,
    };
    let list = read_list_snap(store, &key);
    let vibe_preparing = list.vibe_preparing;
    let vibe_slow = list.vibe_slow;
    let loading = list.loading || (!list.loaded && !list.error) || vibe_preparing;
    let error = if list.items.is_empty() {
        list.trouble
    } else {
        None
    };
    let more_error = !list.items.is_empty() && list.error && !list.loading_more;
    let more = list.more && !more_error;
    let tracks: Vec<SearchTrackItem> = if vibe_preparing {
        Vec::new()
    } else {
        list.items
            .iter()
            .map(|urn| read_track_item(store, urn, None))
            .collect()
    };
    SearchTracksView {
        mode,
        selection_key: Some(crate::ui_selection::selection_slice_key("search:tracks")),
        query: query.to_owned(),
        layout,
        tracks,
        loading,
        fetching_more: list.loading_more,
        more,
        error,
        more_error,
        vibe_preparing,
        vibe_slow,
    }
}

pub fn strip_key(source: SearchSource, kind: StripKind, q: &str) -> ListKey {
    ListKey::SearchStrip {
        source,
        kind,
        q: q.to_owned(),
    }
}
