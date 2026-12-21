use std::collections::HashMap;

use sc_app::{Slice, Store};
use sc_library::genre_color;
use serde::Serialize;
use serde_json::Value;

use super::types::{CollectionLikeView, CollectionPlayView, CollectionTrackItem};
use crate::ui_home::display::read_rating;

pub fn non_empty(value: Option<&str>) -> Option<String> {
    let trimmed = value?.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

pub fn user_route(urn: Option<&str>) -> Option<String> {
    let urn = non_empty(urn)?;
    Some(format!("/user/{}", crate::ui_search::encode_uri(&urn)))
}

pub fn track_artist_route(v: &Value) -> Option<String> {
    let primary_id = v.pointer("/enrichment/primary_artist/id").and_then(|raw| {
        raw.as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .or_else(|| raw.as_u64().map(|n| n.to_string()))
    });
    if let Some(id) = primary_id {
        return Some(format!("/artist/{}", crate::ui_search::encode_uri(&id)));
    }
    user_route(v.pointer("/user/urn").and_then(Value::as_str))
}

pub fn current_track_urn(store: &Store) -> Option<String> {
    store
        .get(sc_player::NOW_KEY)?
        .value
        .get("track")?
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

pub fn set_if_changed<T: PartialEq + Clone + Serialize + Send + Sync + 'static>(
    slice: &Slice<T>,
    next: T,
) {
    if slice.read(|cur| *cur != next) {
        slice.set(next);
    }
}

pub fn unique_keys(urns: &[String]) -> Vec<String> {
    let mut counts: HashMap<&str, usize> = HashMap::with_capacity(urns.len());
    urns.iter()
        .map(|urn| {
            let entry = counts.entry(urn.as_str()).or_insert(0);
            *entry += 1;
            if *entry == 1 {
                urn.clone()
            } else {
                format!("{urn}#{}", *entry)
            }
        })
        .collect()
}

pub fn value_is_wanted(v: &Value) -> bool {
    v.pointer("/enrichment/availability")
        .and_then(Value::as_str)
        .is_some_and(|a| a == "wanted")
}

pub fn track_is_wanted(store: &Store, urn: &str) -> bool {
    store
        .get(&format!("track:{urn}"))
        .is_some_and(|s| value_is_wanted(&s.value))
}

pub fn read_collection_track(
    store: &Store,
    urn: &str,
    key: String,
    with_genre_color: bool,
) -> CollectionTrackItem {
    let rating = read_rating(store, urn);
    let Some(slice) = store.get(&format!("track:{urn}")) else {
        return CollectionTrackItem {
            key,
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
            genre_color: None,
            rating,
            has_video: false,
            wanted: false,
            release_year: None,
            release_date: None,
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
    let g_color = if with_genre_color {
        non_empty(v.get("genre").and_then(Value::as_str)).and_then(|g| genre_color(&g))
    } else {
        None
    };
    let has_video = v
        .get("videos")
        .and_then(Value::as_array)
        .is_some_and(|arr| !arr.is_empty());
    let wanted = v
        .pointer("/enrichment/availability")
        .and_then(Value::as_str)
        .is_some_and(|a| a == "wanted");
    let release_year = v
        .pointer("/enrichment/release_year")
        .and_then(Value::as_u64)
        .or_else(|| v.get("release_year").and_then(Value::as_u64))
        .and_then(|y| u32::try_from(y).ok())
        .filter(|&y| y > 1900);
    let release_date = non_empty(
        v.pointer("/enrichment/release_date")
            .and_then(Value::as_str),
    )
    .or_else(|| non_empty(v.get("release_date").and_then(Value::as_str)));
    CollectionTrackItem {
        key,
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
        genre_color: g_color,
        rating,
        has_video,
        wanted,
        release_year,
        release_date,
    }
}

pub fn build_play_view(store: &Store, urns: &[String]) -> CollectionPlayView {
    let Some(now) = store.get(sc_player::NOW_KEY) else {
        return CollectionPlayView {
            total: urns.len(),
            ..Default::default()
        };
    };
    let current = now
        .value
        .get("track")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    let playing = now
        .value
        .get("playing")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let active_index = current.and_then(|cur| urns.iter().position(|u| u == cur));
    CollectionPlayView {
        playing_from: playing && active_index.is_some(),
        paused_from: !playing && active_index.is_some(),
        active_index,
        total: urns.len(),
    }
}

pub fn build_like_view(
    store: &Store,
    urn: Option<&str>,
    include_count: bool,
) -> CollectionLikeView {
    let Some(urn) = urn else {
        return CollectionLikeView::default();
    };
    let liked = store
        .get(&format!("reaction:{urn}"))
        .and_then(|s| s.value.get("liked").and_then(Value::as_bool))
        .unwrap_or(false);
    let count = if include_count {
        store
            .get(&format!("playlist:{urn}"))
            .and_then(|s| s.value.get("likes_count").and_then(Value::as_u64))
    } else {
        None
    };
    CollectionLikeView {
        urn: Some(urn.to_owned()),
        liked,
        count,
    }
}

#[cfg(test)]
mod tests {
    use super::{track_artist_route, user_route, value_is_wanted};
    use serde_json::json;

    #[test]
    fn track_artist_route_prefers_enrichment_primary_artist() {
        let track = json!({
            "enrichment": { "primary_artist": { "id": "artist/42" } },
            "user": { "urn": "soundcloud:users:99" }
        });
        assert_eq!(
            track_artist_route(&track).as_deref(),
            Some("/artist/artist%2F42")
        );

        let numeric = json!({
            "enrichment": { "primary_artist": { "id": 777 } },
            "user": { "urn": "soundcloud:users:99" }
        });
        assert_eq!(track_artist_route(&numeric).as_deref(), Some("/artist/777"));
    }

    #[test]
    fn track_artist_route_falls_back_to_uploader_urn() {
        let track = json!({ "user": { "urn": "soundcloud:users:99" } });
        assert_eq!(
            track_artist_route(&track).as_deref(),
            Some("/user/soundcloud%3Ausers%3A99")
        );
        assert_eq!(user_route(Some("  ")), None);
    }

    #[test]
    fn value_is_wanted_matches_enrichment_availability() {
        assert!(value_is_wanted(
            &json!({ "enrichment": { "availability": "wanted" } })
        ));
        assert!(!value_is_wanted(
            &json!({ "enrichment": { "availability": "playable" } })
        ));
        assert!(!value_is_wanted(&json!({})));
    }
}
