use std::collections::HashSet;

use sc_app::Store;
use sc_library::{Album, HistoryEntry, Library, ListKey};
use sc_model::{Playlist, PlaylistKind};
use serde_json::Value;

use super::layout::read_list;
use super::types::{
    LibraryHistoryItem, LibraryLocalItem, LibraryPlaylistItem, LibraryTrackItem, LibraryUserItem,
};
use crate::ui_collection::helpers::{track_artist_route, user_route};
use crate::ui_home::display::{read_history_track, read_rating};

fn non_empty(value: Option<&str>) -> Option<String> {
    let trimmed = value?.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

pub fn read_track_item(store: &Store, urn: &str, heard: bool) -> LibraryTrackItem {
    let rating = read_rating(store, urn);
    let superliked = store
        .get(&format!("reaction:{urn}"))
        .and_then(|s| s.value.get("superliked").and_then(Value::as_bool))
        .unwrap_or(false);
    let Some(slice) = store.get(&format!("track:{urn}")) else {
        return LibraryTrackItem {
            key: urn.to_owned(),
            urn: urn.to_owned(),
            title: String::new(),
            artist: String::new(),
            artist_urn: None,
            artist_route: None,
            album_id: None,
            cover_raw: None,
            duration_ms: 0,
            plays: None,
            likes: None,
            age: None,
            genre: None,
            rating,
            has_video: false,
            superliked,
            heard,
        };
    };
    let v = &slice.value;
    let title = non_empty(v.pointer("/display/title").and_then(Value::as_str))
        .or_else(|| non_empty(v.get("title").and_then(Value::as_str)))
        .unwrap_or_default();
    let artist = non_empty(v.pointer("/display/artist_line").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/username").and_then(Value::as_str)))
        .unwrap_or_default();
    let artist_urn = non_empty(v.pointer("/user/urn").and_then(Value::as_str));
    let artist_route = track_artist_route(v);
    let album_id = v
        .pointer("/enrichment/album/id")
        .and_then(|raw| {
            raw.as_str()
                .map(str::to_owned)
                .or_else(|| raw.as_u64().map(|n| n.to_string()))
        })
        .filter(|s| !s.trim().is_empty());
    let cover_raw = non_empty(v.get("artwork_url").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str)));
    let duration_ms = v.get("duration").and_then(Value::as_u64).unwrap_or(0);
    let plays = v.get("playback_count").and_then(Value::as_u64);
    let likes = v
        .get("favoritings_count")
        .and_then(Value::as_u64)
        .or_else(|| v.get("likes_count").and_then(Value::as_u64));
    let age = non_empty(v.get("created_at").and_then(Value::as_str))
        .or_else(|| non_empty(v.get("release_date").and_then(Value::as_str)));
    let genre = non_empty(v.get("genre").and_then(Value::as_str));
    let has_video = v
        .get("videos")
        .and_then(Value::as_array)
        .is_some_and(|arr| !arr.is_empty());
    LibraryTrackItem {
        key: urn.to_owned(),
        urn: urn.to_owned(),
        title,
        artist,
        artist_urn,
        artist_route,
        album_id,
        cover_raw,
        duration_ms,
        plays,
        likes,
        age,
        genre,
        rating,
        has_video,
        superliked,
        heard,
    }
}

pub fn read_playlist_item(store: &Store, urn: &str) -> Option<LibraryPlaylistItem> {
    let slice = store.get(&format!("playlist:{urn}"))?;
    let pl: Playlist = serde_json::from_value((*slice.value).clone()).ok()?;
    let release_kind = pl.release_kind();
    let cover_raw = non_empty(pl.artwork_url.as_deref());
    Some(LibraryPlaylistItem {
        urn: pl.urn,
        album_id: None,
        title: pl.title,
        owner: pl.user.username,
        cover_raw,
        track_count: Some(u64::from(pl.track_count)),
        likes_count: pl.likes_count.map(u64::from),
        sharing: pl.sharing,
        release_kind,
        genre: non_empty(pl.genre.as_deref()),
    })
}

pub fn read_liked_catalog_albums(
    store: &Store,
    library: &Library,
    filter: &str,
) -> Vec<LibraryPlaylistItem> {
    let q = filter.trim().to_ascii_lowercase();
    library
        .liked_catalog_albums()
        .into_iter()
        .filter_map(|id| {
            let list = read_list(store, &ListKey::Album { id: id.clone() });
            let album = list
                .page
                .as_ref()
                .and_then(|p| p.get("album"))
                .and_then(|v| serde_json::from_value::<Album>(v.clone()).ok());
            let (title, owner, cover_raw, track_count) = match album {
                Some(a) => (
                    a.title,
                    a.primary_artist.map(|p| p.name).unwrap_or_default(),
                    non_empty(a.cover_url.as_deref()),
                    (!list.items.is_empty()).then_some(list.items.len() as u64),
                ),
                None => (id.clone(), String::new(), None, None),
            };
            if !q.is_empty()
                && !title.to_ascii_lowercase().contains(&q)
                && !owner.to_ascii_lowercase().contains(&q)
            {
                return None;
            }
            Some(LibraryPlaylistItem {
                urn: format!("catalog:album:{id}"),
                album_id: Some(id),
                title,
                owner,
                cover_raw,
                track_count,
                likes_count: None,
                sharing: None,
                release_kind: Some(PlaylistKind::Album),
                genre: None,
            })
        })
        .collect()
}

pub fn split_playlist_items(
    store: &Store,
    urns: &[String],
) -> (Vec<LibraryPlaylistItem>, Vec<LibraryPlaylistItem>) {
    let mut sets = Vec::new();
    let mut releases = Vec::new();
    for urn in urns {
        if let Some(item) = read_playlist_item(store, urn) {
            if item.release_kind.is_some() {
                releases.push(item);
            } else {
                sets.push(item);
            }
        }
    }
    (sets, releases)
}

pub fn read_user_item(store: &Store, urn: &str) -> LibraryUserItem {
    let Some(slice) = store.get(&format!("user:{urn}")) else {
        return LibraryUserItem {
            urn: urn.to_owned(),
            id: urn.to_owned(),
            username: String::new(),
            avatar_raw: None,
            followers: None,
        };
    };
    let v = &slice.value;
    let id = v
        .get("id")
        .and_then(|raw| {
            raw.as_u64()
                .map(|n| n.to_string())
                .or_else(|| raw.as_str().map(str::to_owned))
        })
        .unwrap_or_else(|| urn.to_owned());
    let username = non_empty(v.get("username").and_then(Value::as_str)).unwrap_or_default();
    let avatar_raw = non_empty(v.get("avatar_url").and_then(Value::as_str));
    let followers = v.get("followers_count").and_then(Value::as_u64);
    LibraryUserItem {
        urn: urn.to_owned(),
        id,
        username,
        avatar_raw,
        followers,
    }
}

pub fn read_history_items(store: &Store) -> Vec<LibraryHistoryItem> {
    let list = read_list(store, &ListKey::History);
    let mut out = Vec::with_capacity(list.items.len());
    for id in &list.items {
        let Some(entry) = store
            .get(&format!("history:{id}"))
            .and_then(|s| serde_json::from_value::<HistoryEntry>((*s.value).clone()).ok())
        else {
            continue;
        };
        let tr = read_history_track(store, &entry);
        out.push(LibraryHistoryItem {
            id: entry.id,
            track_urn: entry.track_urn,
            title: tr.title,
            artist: tr.artist,
            artist_urn: entry.artist_urn,
            artist_route: tr.artist_route,
            cover_raw: tr.cover_raw,
            duration_ms: tr.duration_ms,
            played_at: entry.played_at,
        });
    }
    out
}

pub fn deduped_continue_tracks(store: &Store, limit: usize) -> Vec<LibraryTrackItem> {
    let list = read_list(store, &ListKey::History);
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for id in &list.items {
        if out.len() >= limit {
            break;
        }
        let Some(entry) = store
            .get(&format!("history:{id}"))
            .and_then(|s| serde_json::from_value::<HistoryEntry>((*s.value).clone()).ok())
        else {
            continue;
        };
        if !seen.insert(entry.track_urn.clone()) {
            continue;
        }
        let mut item = read_track_item(store, &entry.track_urn, false);
        if item.title.is_empty() {
            item.title = entry.title;
        }
        if item.artist.is_empty() {
            item.artist = entry.artist_name;
        }
        if item.artist_urn.is_none() {
            item.artist_urn = entry.artist_urn.clone();
        }
        if item.artist_route.is_none() {
            item.artist_route = user_route(entry.artist_urn.as_deref());
        }
        if item.cover_raw.is_none() {
            item.cover_raw = entry.artwork_url;
        }
        if item.duration_ms == 0 {
            item.duration_ms = entry.duration;
        }
        item.key = id.clone();
        out.push(item);
    }
    out
}

pub fn read_local_item(store: &Store, urn: &str) -> Option<LibraryLocalItem> {
    let slice = store.get(&format!("local_track:{urn}"))?;
    let v = &slice.value;
    if v.get("missing").and_then(Value::as_bool).unwrap_or(false) {
        return None;
    }
    let title = non_empty(v.pointer("/track/title").and_then(Value::as_str))
        .or_else(|| non_empty(v.get("file_name").and_then(Value::as_str)))
        .unwrap_or_default();
    let artist = non_empty(v.get("artist").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/track/user/username").and_then(Value::as_str)))
        .unwrap_or_default();
    let cover_raw = non_empty(v.pointer("/track/artwork_url").and_then(Value::as_str));
    let duration_ms = v
        .get("duration_ms")
        .and_then(Value::as_u64)
        .or_else(|| v.pointer("/track/duration").and_then(Value::as_u64))
        .unwrap_or(0);
    Some(LibraryLocalItem {
        urn: urn.to_owned(),
        title,
        artist,
        cover_raw,
        duration_ms,
    })
}

pub fn read_track_genre(store: &Store, urn: &str) -> Option<String> {
    let slice = store.get(&format!("track:{urn}"))?;
    non_empty(slice.value.get("genre").and_then(Value::as_str))
}
