use std::collections::HashSet;

use sc_app::Store;
use sc_library::{Library, ListKey, ReleaseEntry};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::display::{read_track_genre, read_track_item};
use super::layout::ListSnap;
use super::types::LibraryTrackItem;
use crate::ui_collection::helpers::non_empty;
use crate::ui_search::encode_uri;

pub const UI_LIBRARY_RELEASES_KEY: &str = "ui.library_releases";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseFeedFilter {
    #[default]
    All,
    Albums,
    Tracks,
    Unheard,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibraryReleaseAlbumItem {
    pub key: String,
    pub album_id: Option<String>,
    pub sc_playlist_urn: Option<String>,
    pub route: String,
    pub title: String,
    pub artist_name: String,
    pub artist_route: Option<String>,
    pub cover_raw: Option<String>,
    pub release_type: String,
    pub track_count: u32,
    pub available_track_count: u32,
    pub age: Option<String>,
    pub track_urns: Vec<String>,
    pub heard: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LibraryReleaseItem {
    Album { album: LibraryReleaseAlbumItem },
    Track { track: LibraryTrackItem },
}

impl LibraryReleaseItem {
    pub fn heard(&self) -> bool {
        match self {
            Self::Album { album } => album.heard,
            Self::Track { track } => track.heard,
        }
    }

    pub fn is_album(&self) -> bool {
        matches!(self, Self::Album { .. })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibraryReleasesView {
    pub filter: ReleaseFeedFilter,
    pub items: Vec<LibraryReleaseItem>,
    #[ts(type = "number")]
    pub total: usize,
    #[ts(type = "number")]
    pub unheard: usize,
    #[ts(type = "number")]
    pub albums_count: usize,
    #[ts(type = "number")]
    pub tracks_count: usize,
    pub loading: bool,
    pub fetching: bool,
    pub fetching_more: bool,
    pub more: bool,
    pub has_followings: bool,
}

pub fn project_release_items(
    store: &Store,
    library: Option<&Library>,
    list: &ListSnap,
    genre: Option<&str>,
) -> (Vec<LibraryReleaseItem>, Vec<LibraryTrackItem>, usize) {
    let heard_vec = list.releases_heard();
    let heard: HashSet<&str> = heard_vec.iter().map(String::as_str).collect();
    let genre_urns: Option<HashSet<String>> = match (library, genre) {
        (Some(lib), Some(g)) => Some(
            lib.filter_genre(&ListKey::Releases, g)
                .into_iter()
                .collect(),
        ),
        _ => None,
    };

    let entries = list.releases_entries();
    let mut items = Vec::with_capacity(entries.len());
    let mut tracks = Vec::new();
    for entry in entries {
        match entry {
            ReleaseEntry::Album { album } => {
                if let Some(g) = genre {
                    let matches = album.track_urns.iter().any(|u| {
                        read_track_genre(store, u)
                            .is_some_and(|tg| tg.eq_ignore_ascii_case(g))
                    });
                    if !matches {
                        continue;
                    }
                }
                let is_heard = album.is_heard(&heard);
                let album_id = non_empty(album.album_id.as_deref());
                let sc_playlist_urn = non_empty(album.sc_playlist_urn.as_deref());
                let route = if let Some(id) = &album_id {
                    format!("/album/{}", encode_uri(id))
                } else if let Some(urn) = &sc_playlist_urn {
                    format!("/playlist/{}", encode_uri(urn))
                } else {
                    String::new()
                };
                let artist_route = non_empty(album.artist_id.as_deref())
                    .map(|id| format!("/artist/{}", encode_uri(&id)));
                let release_type = if album.release_type.trim().is_empty() {
                    "album".to_owned()
                } else {
                    album.release_type.to_lowercase()
                };
                items.push(LibraryReleaseItem::Album {
                    album: LibraryReleaseAlbumItem {
                        key: album.key,
                        album_id,
                        sc_playlist_urn,
                        route,
                        title: album.title,
                        artist_name: album.artist_name,
                        artist_route,
                        cover_raw: non_empty(album.cover_url.as_deref()),
                        release_type,
                        track_count: album.track_count,
                        available_track_count: album.available_track_count,
                        age: non_empty(album.released_at.as_deref()),
                        track_urns: album.track_urns,
                        heard: is_heard,
                    },
                });
            }
            ReleaseEntry::Track { urn, released_at } => {
                if let Some(allowed) = &genre_urns
                    && !allowed.contains(&urn)
                {
                    continue;
                }
                let mut track = read_track_item(store, &urn, heard.contains(urn.as_str()));
                if let Some(date) = non_empty(released_at.as_deref()) {
                    track.age = Some(date);
                }
                tracks.push(track.clone());
                items.push(LibraryReleaseItem::Track { track });
            }
        }
    }

    let unheard = items.iter().filter(|item| !item.heard()).count();
    (items, tracks, unheard)
}

pub fn build_releases_view(
    store: &Store,
    list: &ListSnap,
    filter: ReleaseFeedFilter,
    has_followings: bool,
) -> LibraryReleasesView {
    let (all_items, _, unheard) = project_release_items(store, None, list, None);
    let total = all_items.len();
    let albums_count = all_items.iter().filter(|i| i.is_album()).count();
    let tracks_count = total.saturating_sub(albums_count);
    let items = match filter {
        ReleaseFeedFilter::All => all_items,
        ReleaseFeedFilter::Albums => all_items.into_iter().filter(|i| i.is_album()).collect(),
        ReleaseFeedFilter::Tracks => all_items.into_iter().filter(|i| !i.is_album()).collect(),
        ReleaseFeedFilter::Unheard => all_items.into_iter().filter(|i| !i.heard()).collect(),
    };
    LibraryReleasesView {
        filter,
        items,
        total,
        unheard,
        albums_count,
        tracks_count,
        loading: list.loading,
        fetching: list.fetching,
        fetching_more: list.loading_more,
        more: list.more,
        has_followings,
    }
}
