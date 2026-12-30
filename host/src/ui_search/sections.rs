use sc_app::Store;
use sc_library::{ListKey, SearchMode, SearchSource, StripKind};

use super::build::strip_key;
use super::display::{read_list_snap, read_track_item};
use super::entities::{
    read_album_chip, read_album_collection, read_artist_chip, read_playlist_chip,
    read_playlist_collection, read_sc_album_chip, read_user_chip,
};
use super::types::{SearchCollectionsView, SearchEntityChip, SearchLyricsView, SearchStripsView};

const CHIPS_PER_KIND: usize = 6;

pub fn build_lyrics_view(
    store: &Store,
    mode: SearchMode,
    q: &str,
    searching: bool,
) -> (SearchLyricsView, bool) {
    if !searching || mode != SearchMode::Catalog {
        return (SearchLyricsView::default(), false);
    }
    let lyrics_list = read_list_snap(store, &ListKey::SearchLyrics { q: q.to_owned() });
    let loading = lyrics_list.loading || (!lyrics_list.loaded && !lyrics_list.error);
    let hits = lyrics_list
        .items
        .iter()
        .map(|urn| read_track_item(store, urn, lyrics_list.lyrics_lines.get(urn).cloned()))
        .collect();
    let error = lyrics_list.items.is_empty() && lyrics_list.error;
    let more_error =
        !lyrics_list.items.is_empty() && lyrics_list.error && !lyrics_list.loading_more;
    let more = lyrics_list.more && !more_error;
    (
        SearchLyricsView {
            hits,
            more,
            fetching_more: lyrics_list.loading_more,
            error,
            more_error,
        },
        loading,
    )
}

pub fn build_strips_view(
    store: &Store,
    mode: SearchMode,
    q: &str,
    searching: bool,
) -> SearchStripsView {
    if !searching || mode == SearchMode::Vibe {
        return SearchStripsView {
            query: q.to_owned(),
            mode,
            ..Default::default()
        };
    }
    if mode == SearchMode::Soundcloud {
        let users_list = read_list_snap(
            store,
            &strip_key(SearchSource::Soundcloud, StripKind::Users, q),
        );
        let albums_list = read_list_snap(
            store,
            &strip_key(SearchSource::Soundcloud, StripKind::Albums, q),
        );
        let playlists_list = read_list_snap(
            store,
            &strip_key(SearchSource::Soundcloud, StripKind::Playlists, q),
        );
        let loading = users_list.loading
            || albums_list.loading
            || playlists_list.loading
            || (!users_list.loaded && !users_list.error)
            || (!albums_list.loaded && !albums_list.error)
            || (!playlists_list.loaded && !playlists_list.error);
        let error = users_list.error || albums_list.error || playlists_list.error;
        if loading {
            return SearchStripsView {
                query: q.to_owned(),
                mode,
                loading: true,
                error: false,
                ..Default::default()
            };
        }
        return SearchStripsView {
            query: q.to_owned(),
            mode,
            sc_user_chips: users_list
                .items
                .iter()
                .filter_map(|urn| read_user_chip(store, urn))
                .collect(),
            sc_album_chips: albums_list
                .items
                .iter()
                .filter_map(|urn| read_sc_album_chip(store, urn))
                .collect(),
            sc_playlist_chips: playlists_list
                .items
                .iter()
                .filter_map(|urn| read_playlist_chip(store, urn))
                .collect(),
            loading: false,
            error,
            ..Default::default()
        };
    }

    let artists_list = read_list_snap(
        store,
        &strip_key(SearchSource::Catalog, StripKind::Artists, q),
    );
    let users_list = read_list_snap(
        store,
        &strip_key(SearchSource::Catalog, StripKind::Users, q),
    );
    let playlists_list = read_list_snap(
        store,
        &strip_key(SearchSource::Catalog, StripKind::Playlists, q),
    );
    let albums_list = read_list_snap(
        store,
        &strip_key(SearchSource::Catalog, StripKind::Albums, q),
    );
    let strips = [&artists_list, &users_list, &playlists_list, &albums_list];
    let loading = strips.iter().any(|l| l.loading || (!l.loaded && !l.error));
    if loading {
        return SearchStripsView {
            query: q.to_owned(),
            mode,
            loading: true,
            ..Default::default()
        };
    }
    let error = strips.iter().any(|l| l.error);
    let artist_chips: Vec<SearchEntityChip> = artists_list
        .items
        .iter()
        .filter_map(|id| read_artist_chip(store, id))
        .collect();
    let user_chips: Vec<SearchEntityChip> = users_list
        .items
        .iter()
        .filter_map(|urn| read_user_chip(store, urn))
        .collect();
    let playlist_chips: Vec<SearchEntityChip> = playlists_list
        .items
        .iter()
        .filter_map(|urn| read_playlist_chip(store, urn))
        .collect();
    let album_chips: Vec<SearchEntityChip> = albums_list
        .items
        .iter()
        .filter_map(|id| read_album_chip(store, id))
        .collect();

    let mut chips = Vec::new();
    chips.extend(artist_chips.iter().take(CHIPS_PER_KIND).cloned());
    chips.extend(user_chips.iter().take(CHIPS_PER_KIND).cloned());
    chips.extend(playlist_chips.iter().take(CHIPS_PER_KIND).cloned());
    chips.extend(album_chips.iter().take(CHIPS_PER_KIND).cloned());

    let mut performer_chips = artist_chips;
    performer_chips.extend(user_chips);

    SearchStripsView {
        query: q.to_owned(),
        mode,
        chips,
        performer_chips,
        loading: false,
        error,
        ..Default::default()
    }
}

pub fn build_collections_view(
    store: &Store,
    mode: SearchMode,
    q: &str,
    searching: bool,
) -> SearchCollectionsView {
    if !searching || mode != SearchMode::Catalog {
        return SearchCollectionsView {
            query: q.to_owned(),
            ..Default::default()
        };
    }
    let albums_list = read_list_snap(
        store,
        &strip_key(SearchSource::Catalog, StripKind::Albums, q),
    );
    let playlists_list = read_list_snap(
        store,
        &ListKey::SearchPlaylists {
            q: q.to_owned(),
            user: None,
        },
    );
    let playlists_more_error =
        !playlists_list.items.is_empty() && playlists_list.error && !playlists_list.loading_more;
    let playlists_more = playlists_list.more && !playlists_more_error;
    SearchCollectionsView {
        query: q.to_owned(),
        albums: albums_list
            .items
            .iter()
            .filter_map(|id| read_album_collection(store, id))
            .collect(),
        albums_loading: albums_list.loading || (!albums_list.loaded && !albums_list.error),
        albums_error: albums_list.error,
        playlists: playlists_list
            .items
            .iter()
            .filter_map(|urn| read_playlist_collection(store, urn))
            .collect(),
        playlists_loading: playlists_list.loading
            || (!playlists_list.loaded && !playlists_list.error),
        playlists_fetching_more: playlists_list.loading_more,
        playlists_more,
        playlists_error: playlists_list.items.is_empty() && playlists_list.error,
        playlists_more_error,
    }
}
