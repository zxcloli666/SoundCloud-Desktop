use sc_app::Store;
use sc_library::{GENRES, SEARCH_KEY, SearchState, TRACK_FAMILY};
use serde_json::Value;

use super::types::{SearchGenreChip, SearchMomentItem, SearchTrackItem};
pub use super::watch::read_list_snap;
use crate::track_ask::value_ask;
use crate::ui_home::display::read_rating;

const MOMENT_FALLBACK_START_MS: u64 = 30_000;
const MOMENT_WINDOW_MS: u64 = 30_000;

pub fn encode_uri(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            )
        {
            out.push(byte as char);
        } else {
            use std::fmt::Write;
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

pub fn non_empty(value: Option<&str>) -> Option<String> {
    let trimmed = value?.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

pub fn read_search_state(store: &Store) -> SearchState {
    let Some(slice) = store.get(SEARCH_KEY) else {
        return SearchState::default();
    };
    let v = &slice.value;
    let history = v
        .get("history")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let prefs = v
        .get("prefs")
        .and_then(|raw| serde_json::from_value(raw.clone()).ok())
        .unwrap_or_default();
    let from = v
        .get("from")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let typed = read_typed(v.get("typed"));
    let discover = read_typed(v.get("discover"));
    let link = v
        .get("link")
        .and_then(|raw| serde_json::from_value(raw.clone()).ok());
    SearchState {
        history,
        prefs,
        from,
        typed,
        discover,
        link,
    }
}

fn read_typed(value: Option<&Value>) -> sc_library::Typed {
    let text = value
        .and_then(|v| v.get("text"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let settled = value
        .and_then(|v| v.get("settled"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    sc_library::Typed { text, settled }
}

pub fn genre_chips() -> Vec<SearchGenreChip> {
    GENRES
        .iter()
        .map(|g| SearchGenreChip {
            key: g.key.to_owned(),
            label: g.label.to_owned(),
            color: g.color.to_owned(),
        })
        .collect()
}

pub fn read_track_item(store: &Store, urn: &str, matched_line: Option<String>) -> SearchTrackItem {
    let rating = read_rating(store, urn);
    let Some(slice) = store.get(&format!("{TRACK_FAMILY}{urn}")) else {
        return SearchTrackItem {
            urn: urn.to_owned(),
            title: String::new(),
            artist: String::new(),
            artist_urn: None,
            album_id: None,
            cover_raw: None,
            duration_ms: 0,
            plays: None,
            likes: None,
            rating,
            has_video: false,
            locked: false,
            matched_line,
        };
    };
    let v = &slice.value;
    let title = non_empty(v.pointer("/display/title").and_then(Value::as_str))
        .or_else(|| non_empty(v.get("title").and_then(Value::as_str)))
        .unwrap_or_default();
    let artist = non_empty(v.pointer("/display/artistLine").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/username").and_then(Value::as_str)))
        .unwrap_or_default();
    let artist_urn = non_empty(v.pointer("/user/urn").and_then(Value::as_str));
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
    let has_video = v
        .get("videos")
        .and_then(Value::as_array)
        .is_some_and(|arr| !arr.is_empty());
    let access = v.get("access").and_then(Value::as_str);
    let policy = v.get("policy").and_then(Value::as_str);
    let locked =
        matches!(access, Some("preview" | "blocked")) || matches!(policy, Some("SNIP" | "BLOCK"));
    SearchTrackItem {
        urn: urn.to_owned(),
        title,
        artist,
        artist_urn,
        album_id,
        cover_raw,
        duration_ms,
        plays,
        likes,
        rating,
        has_video,
        locked,
        matched_line,
    }
}

pub fn read_moment_item(store: &Store, urn: &str) -> Option<SearchMomentItem> {
    let slice = store.get(&format!("{TRACK_FAMILY}{urn}"))?;
    let v = &slice.value;
    let access = v.get("access").and_then(Value::as_str);
    let policy = v.get("policy").and_then(Value::as_str);
    if matches!(access, Some("preview" | "blocked")) || matches!(policy, Some("SNIP" | "BLOCK")) {
        return None;
    }
    let item = read_track_item(store, urn, None);
    let hl_start = v.pointer("/highlight/startMs").and_then(Value::as_u64);
    let hl_len = v.pointer("/highlight/lengthMs").and_then(Value::as_u64);
    let (start_ms, end_ms) = moment_window(item.duration_ms, hl_start, hl_len);
    Some(SearchMomentItem {
        urn: item.urn,
        title: item.title,
        artist: item.artist,
        artist_urn: item.artist_urn,
        cover_raw: item.cover_raw,
        duration_ms: item.duration_ms,
        start_ms,
        end_ms,
        has_video: item.has_video,
        ask: value_ask(v),
    })
}

pub fn first_video_url(store: &Store, urn: &str) -> Option<String> {
    let slice = store.get(&format!("{TRACK_FAMILY}{urn}"))?;
    slice
        .value
        .get("videos")?
        .as_array()?
        .iter()
        .find_map(|v| v.get("url").and_then(Value::as_str).map(ToOwned::to_owned))
}

pub fn moment_window(
    duration_ms: u64,
    highlight_start: Option<u64>,
    highlight_len: Option<u64>,
) -> (u64, u64) {
    if let Some(start) = highlight_start {
        let len = highlight_len.unwrap_or(MOMENT_WINDOW_MS).max(5_000);
        let end = if duration_ms > 0 {
            (start + len).min(duration_ms)
        } else {
            start + len
        };
        return (start, end);
    }
    if duration_ms == 0 {
        return (
            MOMENT_FALLBACK_START_MS,
            MOMENT_FALLBACK_START_MS + MOMENT_WINDOW_MS,
        );
    }
    if duration_ms <= MOMENT_WINDOW_MS {
        return (0, duration_ms);
    }
    let start = (duration_ms / 3).min(duration_ms.saturating_sub(MOMENT_WINDOW_MS));
    let end = (start + MOMENT_WINDOW_MS).min(duration_ms);
    (start, end)
}

pub fn read_track_raw(store: &Store, urn: &str) -> Option<sc_model::Track> {
    let slice = store.get(&format!("{TRACK_FAMILY}{urn}"))?;
    serde_json::from_value((*slice.value).clone()).ok()
}
