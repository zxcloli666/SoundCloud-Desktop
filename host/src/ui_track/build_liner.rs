use sc_app::Store;
use sc_library::{ListKey, parse_tags};
use serde_json::Value;

use super::build_hero::read_track_value;
use super::build_wave::track_full_duration_ms;
use super::rich_text::parse_rich_text;
use super::types::{
    TrackCreditItem, TrackCreditKind, TrackLikeView, TrackLinerView, TrackLyricsTab,
    TrackLyricsView, TrackPlayView,
};
use crate::ui_collection::helpers::non_empty;
use crate::ui_library::layout::read_list;

pub fn build_play(store: &Store, urn: &str) -> TrackPlayView {
    let now = store.get(sc_player::NOW_KEY);
    let current = now
        .as_ref()
        .and_then(|s| s.value.get("track").and_then(Value::as_str));
    let playing = now
        .as_ref()
        .and_then(|s| s.value.get("playing").and_then(Value::as_bool))
        .unwrap_or(false);
    let is_current = current == Some(urn);
    let has_video = read_track_value(store, urn)
        .and_then(|v| {
            v.get("videos")
                .and_then(Value::as_array)
                .map(|a| !a.is_empty())
        })
        .unwrap_or(false);
    TrackPlayView {
        urn: Some(urn.to_owned()),
        is_current,
        is_playing: is_current && playing,
        has_video,
    }
}

pub fn build_like(store: &Store, urn: &str) -> TrackLikeView {
    let reaction = store.get(&format!("reaction:{urn}"));
    let liked = reaction
        .as_ref()
        .and_then(|s| s.value.get("liked").and_then(Value::as_bool))
        .unwrap_or(false);
    let superliked = reaction
        .as_ref()
        .and_then(|s| s.value.get("superliked").and_then(Value::as_bool))
        .unwrap_or(false)
        && liked;
    let disliked = reaction
        .as_ref()
        .and_then(|s| s.value.get("disliked").and_then(Value::as_bool))
        .unwrap_or(false);

    let likes_count = read_track_value(store, urn).and_then(|v| {
        let base = v
            .get("favoritings_count")
            .and_then(Value::as_u64)
            .or_else(|| v.get("likes_count").and_then(Value::as_u64))?;
        let base_liked = v
            .get("user_favorite")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        Some(match (base_liked, liked) {
            (false, true) => base.saturating_add(1),
            (true, false) => base.saturating_sub(1),
            _ => base,
        })
    });

    let in_playlist = !read_list(
        store,
        &ListKey::PlaylistsWith {
            urn: urn.to_owned(),
        },
    )
    .items
    .is_empty();
    let saved_offline = store
        .get(sc_cache::SAVED_KEY)
        .and_then(|s| s.value.get("urns").and_then(Value::as_array).cloned())
        .is_some_and(|arr| arr.iter().any(|item| item.as_str() == Some(urn)));

    TrackLikeView {
        urn: Some(urn.to_owned()),
        liked,
        superliked,
        disliked,
        likes_count,
        in_playlist,
        saved_offline,
    }
}

pub fn build_liner(store: &Store, urn: &str) -> TrackLinerView {
    let Some(v) = read_track_value(store, urn) else {
        return TrackLinerView {
            urn: Some(urn.to_owned()),
            ..Default::default()
        };
    };
    let plays = v.get("playback_count").and_then(Value::as_u64);
    let likes = v
        .get("favoritings_count")
        .and_then(Value::as_u64)
        .or_else(|| v.get("likes_count").and_then(Value::as_u64));
    let reposts = v.get("reposts_count").and_then(Value::as_u64);
    let comments = v.get("comment_count").and_then(Value::as_u64);
    let description = non_empty(v.get("description").and_then(Value::as_str));
    let tags = v
        .get("tag_list")
        .and_then(Value::as_str)
        .map(parse_tags)
        .unwrap_or_default();

    let mut credits = Vec::new();
    if let Some(title) = non_empty(v.pointer("/enrichment/album/title").and_then(Value::as_str)) {
        let target = v
            .pointer("/enrichment/album/id")
            .and_then(|raw| {
                raw.as_str()
                    .map(str::to_owned)
                    .or_else(|| raw.as_u64().map(|n| n.to_string()))
            })
            .filter(|s| !s.trim().is_empty())
            .map(|id| format!("/album/{id}"));
        credits.push(TrackCreditItem {
            kind: TrackCreditKind::Album,
            value: title,
            target,
        });
    }
    if let Some(rel) = non_empty(v.get("release_date").and_then(Value::as_str))
        .or_else(|| {
            non_empty(
                v.pointer("/enrichment/release_date")
                    .and_then(Value::as_str),
            )
        })
        .or_else(|| {
            v.get("release_year")
                .and_then(Value::as_u64)
                .or_else(|| {
                    v.pointer("/enrichment/release_year")
                        .and_then(Value::as_u64)
                })
                .map(|y| y.to_string())
        })
    {
        credits.push(TrackCreditItem {
            kind: TrackCreditKind::Released,
            value: rel,
            target: None,
        });
    }
    if let Some(lang) = non_empty(v.get("language").and_then(Value::as_str)) {
        credits.push(TrackCreditItem {
            kind: TrackCreditKind::Language,
            value: lang,
            target: None,
        });
    }
    let duration = v.get("duration").and_then(Value::as_u64).unwrap_or(0);
    if let Some(full) = v
        .get("full_duration")
        .and_then(Value::as_u64)
        .filter(|&f| f > 0 && f != duration)
    {
        credits.push(TrackCreditItem {
            kind: TrackCreditKind::FullLength,
            value: full.to_string(),
            target: None,
        });
    }
    if let Some(isrc) = non_empty(
        v.pointer("/publisher_metadata/isrc")
            .and_then(Value::as_str),
    ) {
        credits.push(TrackCreditItem {
            kind: TrackCreditKind::Isrc,
            value: isrc,
            target: None,
        });
    }

    let max_seconds = (track_full_duration_ms(store, urn) as f64) / 1000.0;
    let description_parts = description
        .as_deref()
        .map(|d| parse_rich_text(d, max_seconds))
        .unwrap_or_default();
    TrackLinerView {
        urn: Some(urn.to_owned()),
        plays,
        likes,
        reposts,
        comments,
        description,
        description_parts,
        credits,
        tags,
        max_seconds,
    }
}

pub fn build_lyrics(_store: &Store, urn: &str, open: bool, tab: TrackLyricsTab) -> TrackLyricsView {
    TrackLyricsView {
        urn: Some(urn.to_owned()),
        open,
        tab,
    }
}
