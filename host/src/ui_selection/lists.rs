use sc_app::Store;
use sc_cache::Cache;
use sc_model::Track;
use sc_player::QUEUE_KEY;
use serde_json::Value;

use crate::ui_album::UI_ALBUM_TRACKS_KEY;
use crate::ui_artist::{UI_ARTIST_COVERS_KEY, UI_ARTIST_TRACKS_KEY};
use crate::ui_library::UI_LIBRARY_COLLECTION_KEY;
use crate::ui_offline::UI_OFFLINE_LIST_KEY;
use crate::ui_playlist::UI_PLAYLIST_TRACKS_KEY;
use crate::ui_search::UI_SEARCH_TRACKS_KEY;
use crate::ui_track::UI_TRACK_SLEEVE_KEY;
use crate::ui_user::UI_USER_TRACKS_KEY;

use super::types::UI_SELECTION_FAMILY;

pub(crate) fn list_id_from_key(key: &str) -> &str {
    key.strip_prefix(UI_SELECTION_FAMILY).unwrap_or(key)
}

pub(crate) fn ordered_urns_for_list(store: &Store, list_id: &str) -> Vec<String> {
    if list_id.starts_with("library:likes") || list_id.starts_with("library:superlikes") {
        return read_urns(store, UI_LIBRARY_COLLECTION_KEY, "tracks", "urn", false);
    }
    if list_id.starts_with("library:history") {
        return read_urns(
            store,
            UI_LIBRARY_COLLECTION_KEY,
            "history",
            "trackUrn",
            false,
        );
    }
    if list_id.starts_with("library:dislikes") {
        return read_urns(store, UI_LIBRARY_COLLECTION_KEY, "tracks", "urn", false);
    }
    if list_id.starts_with("playlist:") {
        return read_urns(store, UI_PLAYLIST_TRACKS_KEY, "tracks", "urn", true);
    }
    if list_id.starts_with("album:") {
        return read_urns(store, UI_ALBUM_TRACKS_KEY, "available", "urn", true);
    }
    if list_id.starts_with("artist:") && list_id.ends_with(":covers") {
        return read_urns(store, UI_ARTIST_COVERS_KEY, "tracks", "urn", true);
    }
    if list_id.starts_with("artist:") {
        return read_urns(store, UI_ARTIST_TRACKS_KEY, "available", "urn", true);
    }
    if list_id.starts_with("user:") {
        return read_urns(store, UI_USER_TRACKS_KEY, "tracks", "urn", true);
    }
    if list_id.starts_with("search:") {
        return read_urns(store, UI_SEARCH_TRACKS_KEY, "tracks", "urn", true);
    }
    if list_id.starts_with("track:") {
        return read_urns(store, UI_TRACK_SLEEVE_KEY, "related", "urn", true);
    }
    if list_id.starts_with("offline:") {
        return read_string_array(store, UI_OFFLINE_LIST_KEY, "items");
    }
    if list_id == "queue" {
        return read_string_array(store, QUEUE_KEY, "tracks");
    }
    Vec::new()
}

pub(crate) fn resolve_tracks(store: &Store, cache: &Cache, urns: &[String]) -> Vec<Track> {
    let mut out = Vec::with_capacity(urns.len());
    for urn in urns {
        if let Some(track) = read_track_entity(store, cache, urn)
            && !track.is_locked()
        {
            out.push(track);
        }
    }
    out
}

pub(crate) fn read_track_entity(store: &Store, cache: &Cache, urn: &str) -> Option<Track> {
    if urn.starts_with("local:track:") {
        let slice = store.get(&format!("local_track:{urn}"))?;
        let raw = slice.value.get("track")?;
        return serde_json::from_value(raw.clone()).ok();
    }
    if let Some(slice) = store.get(&format!("track:{urn}"))
        && let Ok(track) = serde_json::from_value::<Track>((*slice.value).clone())
    {
        return Some(track);
    }
    cache.offline_track(urn)
}

fn read_urns(
    store: &Store,
    slice_key: &str,
    field: &str,
    urn_field: &str,
    skip_locked: bool,
) -> Vec<String> {
    let Some(slice) = store.get(slice_key) else {
        return Vec::new();
    };
    let Some(arr) = slice.value.get(field).and_then(Value::as_array) else {
        return Vec::new();
    };
    arr.iter()
        .filter(|item| {
            !skip_locked || !item.get("locked").and_then(Value::as_bool).unwrap_or(false)
        })
        .filter_map(|item| item.get(urn_field).and_then(Value::as_str))
        .filter(|u| !u.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn read_string_array(store: &Store, slice_key: &str, field: &str) -> Vec<String> {
    let Some(slice) = store.get(slice_key) else {
        return Vec::new();
    };
    let Some(arr) = slice.value.get(field).and_then(Value::as_array) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(Value::as_str)
        .filter(|u| !u.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}
