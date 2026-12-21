use sc_app::{Builder, Slice, Store};
use sc_library::TrackRating;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::ui_gate::{Batch, run_projection};
use crate::ui_home::display::read_rating;

pub const UI_PLAYER_TRACK_KEY: &str = "ui.player_track";
pub const UI_PLAYER_REACTIONS_KEY: &str = "ui.player_reactions";

const PLAYER_NOW_KEY: &str = "player.now";
const LOCAL_PREFIX: &str = "local:track:";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlayerTrackView {
    pub urn: Option<String>,
    pub is_local: bool,
    pub title: String,
    pub artist: String,
    pub cover_raw: Option<String>,
    pub primary_artist_id: Option<String>,
    pub user_urn: Option<String>,
    pub artist_route: Option<String>,
    pub album_route: Option<String>,
    pub album_title: Option<String>,
    pub quality: Option<String>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub rating: Option<TrackRating>,
    pub has_video: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlayerReactionsView {
    pub urn: Option<String>,
    pub usable: bool,
    pub liked: bool,
    pub superliked: bool,
    pub disliked: bool,
}

pub fn register(app: &mut Builder) -> AbortHandle {
    let store = app.store().clone();
    let mut last_quality: Option<String> = None;
    let initial_track = build_track_view(&store, &mut last_quality);
    let initial_reactions = build_reactions_view(&store);

    let track_slice: Slice<PlayerTrackView> = app.slice(UI_PLAYER_TRACK_KEY, initial_track.clone());
    let reactions_slice: Slice<PlayerReactionsView> =
        app.slice(UI_PLAYER_REACTIONS_KEY, initial_reactions.clone());

    let mut last_track = initial_track;
    let mut last_reactions = initial_reactions;
    let drawing = app.watch_drawing();

    app.runtime()
        .spawn(async move {
            run_projection(store.clone(), drawing, move |batch| {
                let hit = match &batch {
                    Batch::All => true,
                    Batch::Keys(keys) => keys
                        .iter()
                        .any(|k| is_relevant(k, last_track.urn.as_deref())),
                };
                if !hit {
                    return;
                }
                let next_track = build_track_view(&store, &mut last_quality);
                if next_track != last_track {
                    track_slice.set(next_track.clone());
                    last_track = next_track;
                }
                let next_reactions = build_reactions_view(&store);
                if next_reactions != last_reactions {
                    reactions_slice.set(next_reactions.clone());
                    last_reactions = next_reactions;
                }
            })
            .await;
        })
        .abort_handle()
}

fn is_relevant(key: &str, current_urn: Option<&str>) -> bool {
    if key == PLAYER_NOW_KEY {
        return true;
    }
    let Some(urn) = current_urn else {
        return false;
    };
    key.strip_prefix("track:").is_some_and(|u| u == urn)
        || key.strip_prefix("local_track:").is_some_and(|u| u == urn)
        || key.strip_prefix("reaction:").is_some_and(|u| u == urn)
        || key.strip_prefix("rating:").is_some_and(|u| u == urn)
}

fn non_empty(value: Option<&str>) -> Option<String> {
    let trimmed = value?.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn read_now(store: &Store) -> (Option<String>, Option<String>) {
    let Some(slice) = store.get(PLAYER_NOW_KEY) else {
        return (None, None);
    };
    let urn = slice
        .value
        .get("track")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let quality = slice
        .value
        .get("quality")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    (urn, quality)
}

fn build_track_view(store: &Store, last_quality: &mut Option<String>) -> PlayerTrackView {
    let (urn, now_quality) = read_now(store);
    let Some(urn) = urn else {
        *last_quality = None;
        return PlayerTrackView::default();
    };
    let is_local = urn.starts_with(LOCAL_PREFIX);
    let quality = if is_local {
        *last_quality = None;
        None
    } else if let Some(q) = now_quality {
        *last_quality = Some(q.clone());
        Some(q)
    } else {
        last_quality.clone()
    };

    if !is_local && let Some(slice) = store.get(&format!("track:{urn}")) {
        let v = &slice.value;
        let title = non_empty(v.pointer("/display/title").and_then(Value::as_str))
            .or_else(|| non_empty(v.get("title").and_then(Value::as_str)))
            .unwrap_or_default();
        let artist = non_empty(v.pointer("/display/artist_line").and_then(Value::as_str))
            .or_else(|| non_empty(v.pointer("/user/username").and_then(Value::as_str)))
            .unwrap_or_default();
        let cover_raw = non_empty(v.get("artwork_url").and_then(Value::as_str))
            .or_else(|| non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str)));
        let primary_artist_id = non_empty(
            v.pointer("/enrichment/primary_artist/id")
                .and_then(Value::as_str),
        );
        let user_urn = non_empty(v.pointer("/user/urn").and_then(Value::as_str));
        let artist_route = primary_artist_id
            .as_deref()
            .map(|id| format!("/artist/{}", crate::ui_search::encode_uri(id)))
            .or_else(|| {
                user_urn
                    .as_deref()
                    .map(|u| format!("/user/{}", crate::ui_search::encode_uri(u)))
            });
        let album_id = non_empty(v.pointer("/enrichment/album/id").and_then(Value::as_str));
        let album_route = album_id
            .as_deref()
            .map(|id| format!("/album/{}", crate::ui_search::encode_uri(id)));
        let album_title = non_empty(v.pointer("/enrichment/album/title").and_then(Value::as_str));
        let duration_ms = v.get("duration").and_then(Value::as_u64).unwrap_or(0);
        let rating = read_rating(store, &urn);
        let has_video = v
            .get("videos")
            .and_then(Value::as_array)
            .is_some_and(|arr| !arr.is_empty());
        return PlayerTrackView {
            urn: Some(urn),
            is_local: false,
            title,
            artist,
            cover_raw,
            primary_artist_id,
            user_urn,
            artist_route,
            album_route,
            album_title,
            quality,
            duration_ms,
            rating,
            has_video,
        };
    }

    if let Some(slice) = store.get(&format!("local_track:{urn}")) {
        let v = &slice.value;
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
        return PlayerTrackView {
            urn: Some(urn),
            is_local,
            title,
            artist,
            cover_raw,
            primary_artist_id: None,
            user_urn: None,
            artist_route: None,
            album_route: None,
            album_title: None,
            quality,
            duration_ms,
            rating: None,
            has_video: false,
        };
    }

    PlayerTrackView {
        urn: Some(urn),
        is_local,
        quality,
        ..PlayerTrackView::default()
    }
}

fn build_reactions_view(store: &Store) -> PlayerReactionsView {
    let (urn, _) = read_now(store);
    let Some(urn) = urn else {
        return PlayerReactionsView::default();
    };
    let usable = !urn.starts_with(LOCAL_PREFIX);
    if !usable {
        return PlayerReactionsView {
            urn: Some(urn),
            usable: false,
            liked: false,
            superliked: false,
            disliked: false,
        };
    }
    let slice = store.get(&format!("reaction:{urn}"));
    let flag = |field: &str| {
        slice
            .as_ref()
            .and_then(|s| s.value.get(field))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    };
    PlayerReactionsView {
        urn: Some(urn),
        usable: true,
        liked: flag("liked"),
        superliked: flag("superliked"),
        disliked: flag("disliked"),
    }
}
