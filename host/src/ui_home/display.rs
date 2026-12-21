use std::collections::HashSet;

use sc_app::Store;
use sc_library::{HistoryEntry, ListKey, RatingQuality, RatingTier, TrackRating};
use scd_settings::HomeShelfTab;
use serde_json::Value;

use super::layout::read_list;
use super::types::{HomeShelfItem, HomeShelfItemKind};

pub struct TrackDisplay {
    pub title: String,
    pub artist: String,
    pub artist_route: Option<String>,
    pub cover_raw: Option<String>,
    pub duration_ms: u64,
    pub age: Option<String>,
    pub rating: Option<TrackRating>,
    pub has_video: bool,
}

pub struct UserDisplay {
    pub id: String,
    pub title: String,
    pub cover_raw: Option<String>,
    pub followers: Option<u64>,
}

pub struct PlaylistDisplay {
    pub title: String,
    pub owner: String,
    pub cover_raw: Option<String>,
    pub track_count: Option<u64>,
}

fn non_empty(value: Option<&str>) -> Option<String> {
    let trimmed = value?.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

pub fn read_rating(store: &Store, urn: &str) -> Option<TrackRating> {
    let slice = store.get(&format!("rating:{urn}"))?;
    let v = &slice.value;
    let tier = match v.get("tier").and_then(Value::as_str)? {
        "analyzed" => RatingTier::Analyzed,
        "cached" => RatingTier::Cached,
        "pending" => RatingTier::Pending,
        "too_long" => RatingTier::TooLong,
        "failed" => RatingTier::Failed,
        _ => return None,
    };
    let quality = match v.get("quality").and_then(Value::as_str) {
        Some("hq") => Some(RatingQuality::Hq),
        Some("uq") => Some(RatingQuality::Uq),
        _ => None,
    };
    Some(TrackRating { tier, quality })
}

pub fn read_track(store: &Store, urn: &str) -> TrackDisplay {
    let rating = read_rating(store, urn);
    let Some(slice) = store.get(&format!("track:{urn}")) else {
        return TrackDisplay {
            title: String::new(),
            artist: String::new(),
            artist_route: None,
            cover_raw: None,
            duration_ms: 0,
            age: None,
            rating,
            has_video: false,
        };
    };
    let v = &slice.value;
    let title = non_empty(v.pointer("/display/title").and_then(Value::as_str))
        .or_else(|| non_empty(v.get("title").and_then(Value::as_str)))
        .unwrap_or_default();
    let artist = non_empty(v.pointer("/display/artist_line").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/username").and_then(Value::as_str)))
        .unwrap_or_default();
    let artist_route = crate::ui_collection::helpers::track_artist_route(v);
    let cover_raw = non_empty(v.get("artwork_url").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str)));
    let duration_ms = v.get("duration").and_then(Value::as_u64).unwrap_or(0);
    let age = non_empty(v.get("created_at").and_then(Value::as_str))
        .or_else(|| non_empty(v.get("release_date").and_then(Value::as_str)));
    let has_video = v
        .get("videos")
        .and_then(Value::as_array)
        .is_some_and(|arr| !arr.is_empty());
    TrackDisplay {
        title,
        artist,
        artist_route,
        cover_raw,
        duration_ms,
        age,
        rating,
        has_video,
    }
}

pub fn read_history_track(store: &Store, entry: &HistoryEntry) -> TrackDisplay {
    let mut info = read_track(store, &entry.track_urn);
    if info.title.is_empty() {
        info.title = entry.title.clone();
    }
    if info.artist.is_empty() {
        info.artist = entry.artist_name.clone();
    }
    if info.artist_route.is_none() {
        info.artist_route = crate::ui_collection::helpers::user_route(entry.artist_urn.as_deref());
    }
    if info.cover_raw.is_none() {
        info.cover_raw = entry.artwork_url.clone();
    }
    if info.duration_ms == 0 {
        info.duration_ms = entry.duration;
    }
    info
}

pub fn read_user(store: &Store, urn: &str) -> UserDisplay {
    let Some(slice) = store.get(&format!("user:{urn}")) else {
        return UserDisplay {
            id: urn.to_owned(),
            title: String::new(),
            cover_raw: None,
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
    let title = non_empty(v.get("username").and_then(Value::as_str)).unwrap_or_default();
    let cover_raw = non_empty(v.get("avatar_url").and_then(Value::as_str));
    let followers = v.get("followers_count").and_then(Value::as_u64);
    UserDisplay {
        id,
        title,
        cover_raw,
        followers,
    }
}

pub fn read_playlist(store: &Store, urn: &str) -> PlaylistDisplay {
    let Some(slice) = store.get(&format!("playlist:{urn}")) else {
        return PlaylistDisplay {
            title: String::new(),
            owner: String::new(),
            cover_raw: None,
            track_count: None,
        };
    };
    let v = &slice.value;
    let title = non_empty(v.get("title").and_then(Value::as_str)).unwrap_or_default();
    let owner = non_empty(v.pointer("/user/username").and_then(Value::as_str)).unwrap_or_default();
    let cover_raw = non_empty(v.get("artwork_url").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str)));
    let track_count = v.get("track_count").and_then(Value::as_u64);
    PlaylistDisplay {
        title,
        owner,
        cover_raw,
        track_count,
    }
}

pub fn shelf_items(
    store: &Store,
    tab: HomeShelfTab,
    items: &[String],
    heard: &HashSet<&str>,
) -> Vec<HomeShelfItem> {
    if tab == HomeShelfTab::History {
        return deduped_history_entries(store)
            .into_iter()
            .map(|(id, entry)| {
                let tr = read_history_track(store, &entry);
                track_shelf_item(id, entry.track_urn, HomeShelfItemKind::Track, false, tr)
            })
            .collect();
    }
    items
        .iter()
        .map(|urn| match tab {
            HomeShelfTab::Artists => {
                let u = read_user(store, urn);
                HomeShelfItem {
                    key: urn.clone(),
                    urn: urn.clone(),
                    kind: HomeShelfItemKind::User,
                    heard: false,
                    title: u.title,
                    subtitle: String::new(),
                    artist_route: None,
                    cover_raw: u.cover_raw,
                    age: None,
                    target_id: Some(u.id),
                    count: u.followers,
                    rating: None,
                    has_video: false,
                }
            }
            HomeShelfTab::Playlists => {
                let p = read_playlist(store, urn);
                HomeShelfItem {
                    key: urn.clone(),
                    urn: urn.clone(),
                    kind: HomeShelfItemKind::Playlist,
                    heard: false,
                    title: p.title,
                    subtitle: p.owner,
                    artist_route: None,
                    cover_raw: p.cover_raw,
                    age: None,
                    target_id: None,
                    count: p.track_count,
                    rating: None,
                    has_video: false,
                }
            }
            HomeShelfTab::Releases => track_shelf_item(
                urn.clone(),
                urn.clone(),
                HomeShelfItemKind::Release,
                heard.contains(urn.as_str()),
                read_track(store, urn),
            ),
            _ => track_shelf_item(
                urn.clone(),
                urn.clone(),
                HomeShelfItemKind::Track,
                false,
                read_track(store, urn),
            ),
        })
        .collect()
}

fn track_shelf_item(
    key: String,
    urn: String,
    kind: HomeShelfItemKind,
    heard: bool,
    tr: TrackDisplay,
) -> HomeShelfItem {
    let age = (kind == HomeShelfItemKind::Release)
        .then_some(tr.age)
        .flatten();
    HomeShelfItem {
        key,
        urn,
        kind,
        heard,
        title: tr.title,
        subtitle: tr.artist,
        artist_route: tr.artist_route,
        cover_raw: tr.cover_raw,
        age,
        target_id: None,
        count: None,
        rating: tr.rating,
        has_video: tr.has_video,
    }
}

fn deduped_history_entries(store: &Store) -> Vec<(String, HistoryEntry)> {
    let list = read_list(store, &ListKey::History);
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for id in &list.items {
        let Some(entry) = store
            .get(&format!("history:{id}"))
            .and_then(|s| serde_json::from_value::<HistoryEntry>((*s.value).clone()).ok())
        else {
            continue;
        };
        if seen.insert(entry.track_urn.clone()) {
            out.push((id.clone(), entry));
        }
    }
    out
}
