use std::collections::HashMap;

use sc_app::Store;
use sc_library::TrackRating;
use sc_model::Track;
use sc_model::display::track_display;
use sc_player::{NOW_KEY, QUEUE_KEY, QueueContextKind, QueueOrigin};
use serde_json::Value;

use crate::ui_home::display::read_rating;

const LOCAL_PREFIX: &str = "local:track:";

pub(crate) struct RawQueue {
    pub tracks: Vec<String>,
    pub index: Option<usize>,
    pub detached: bool,
    pub origins: HashMap<String, QueueOrigin>,
    pub context_kind: Option<QueueContextKind>,
    pub context_id: Option<String>,
}

pub(crate) struct RowMeta {
    pub title: String,
    pub artist: String,
    pub artist_route: Option<String>,
    pub cover_raw: Option<String>,
    pub duration_ms: u64,
    pub rating: Option<TrackRating>,
    pub liked: bool,
    pub superliked: bool,
    pub has_video: bool,
    pub local: bool,
}

pub(crate) fn upcoming_start(raw: &RawQueue) -> usize {
    match raw.index {
        Some(idx) if raw.detached => idx.min(raw.tracks.len()),
        Some(idx) => (idx + 1).min(raw.tracks.len()),
        None => 0,
    }
}

pub(crate) fn read_queue(store: &Store) -> RawQueue {
    let Some(slice) = store.get(QUEUE_KEY) else {
        return RawQueue {
            tracks: Vec::new(),
            index: None,
            detached: false,
            origins: HashMap::new(),
            context_kind: None,
            context_id: None,
        };
    };
    let v = &slice.value;
    let tracks = v
        .get("tracks")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let index = v.get("index").and_then(Value::as_u64).map(|n| n as usize);
    let detached = v.get("detached").and_then(Value::as_bool).unwrap_or(false);
    let mut origins = HashMap::new();
    if let Some(map) = v.get("origins").and_then(Value::as_object) {
        for (urn, val) in map {
            if let Ok(origin) = serde_json::from_value::<QueueOrigin>(val.clone()) {
                origins.insert(urn.clone(), origin);
            }
        }
    }
    let context_kind = v
        .pointer("/context/kind")
        .and_then(|k| serde_json::from_value::<QueueContextKind>(k.clone()).ok());
    let context_id = v
        .pointer("/context/id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    RawQueue {
        tracks,
        index,
        detached,
        origins,
        context_kind,
        context_id,
    }
}

pub(crate) fn has_current_track(store: &Store) -> bool {
    store
        .get(NOW_KEY)
        .and_then(|s| {
            s.value
                .get("track")
                .and_then(Value::as_str)
                .map(|t| !t.is_empty())
        })
        .unwrap_or(false)
}

pub(crate) fn read_autoplay(store: &Store) -> bool {
    store
        .get(sc_settings::SLICE_KEY)
        .and_then(|s| s.value.get("autoplay").and_then(Value::as_bool))
        .unwrap_or(true)
}

pub(crate) fn read_playlist_title(store: &Store, urn: &str) -> Option<String> {
    store
        .get(&format!("playlist:{urn}"))
        .and_then(|s| {
            s.value
                .get("title")
                .and_then(Value::as_str)
                .map(str::trim)
                .map(ToOwned::to_owned)
        })
        .filter(|s| !s.is_empty())
}

pub(crate) fn read_album_title(store: &Store, id: &str) -> Option<String> {
    let key = sc_library::ListKey::Album { id: id.to_owned() }.id();
    store
        .get(&key)
        .and_then(|s| {
            s.value
                .pointer("/page/album/title")
                .and_then(Value::as_str)
                .map(str::trim)
                .map(ToOwned::to_owned)
        })
        .filter(|s| !s.is_empty())
}

pub(crate) fn track_duration(track: &Track) -> u64 {
    u64::from(
        track
            .full_duration
            .filter(|&d| d > 0)
            .unwrap_or(track.duration),
    )
}

pub(crate) fn read_reaction_flags(store: &Store, urn: &str) -> (bool, bool) {
    store
        .get(&format!("reaction:{urn}"))
        .map(|s| {
            let liked = s
                .value
                .get("liked")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let superliked = s
                .value
                .get("superliked")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            (liked, superliked && liked)
        })
        .unwrap_or((false, false))
}

pub(crate) fn row_meta(store: &Store, urn: &str, track: Option<&Track>) -> RowMeta {
    let local = urn.starts_with(LOCAL_PREFIX);
    let rating = if local { None } else { read_rating(store, urn) };
    let (liked, superliked) = if local {
        (false, false)
    } else {
        read_reaction_flags(store, urn)
    };
    let Some(track) = track else {
        return RowMeta {
            title: urn.to_owned(),
            artist: String::new(),
            artist_route: None,
            cover_raw: None,
            duration_ms: 0,
            rating,
            liked,
            superliked,
            has_video: false,
            local,
        };
    };
    let disp = track_display(track);
    let title = if disp.title.is_empty() {
        track.title.clone()
    } else {
        disp.title
    };
    let artist = if disp.artist_line.is_empty() {
        track.user.username.clone()
    } else {
        disp.artist_line
    };
    let artist_route = if local {
        None
    } else {
        crate::ui_menu::track_meta::artist_route(track)
    };
    let cover_raw = track
        .artwork_url
        .clone()
        .filter(|s| !s.is_empty())
        .or_else(|| track.user.avatar_url.clone().filter(|s| !s.is_empty()));
    let has_video = track.videos.as_ref().is_some_and(|v| !v.is_empty());
    RowMeta {
        title,
        artist,
        artist_route,
        cover_raw,
        duration_ms: track_duration(track),
        rating,
        liked,
        superliked,
        has_video,
        local,
    }
}
