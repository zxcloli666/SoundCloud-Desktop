use sc_app::Store;
use sc_library::{ListKey, PLAYLIST_FAMILY, TRACK_FAMILY, USER_FAMILY};
use serde_json::Value;

use super::types::{DiscoverFeaturedItem, DiscoverFeaturedView};
use crate::ui_collection::helpers::non_empty;
use crate::ui_home::display::read_rating;
use crate::ui_library::layout::read_list;

pub(crate) fn build_featured(store: &Store) -> DiscoverFeaturedView {
    let key = ListKey::Featured;
    let present = store.get(&key.family_key()).is_some();
    let list = read_list(store, &key);
    let Some(id) = list.items.first() else {
        return DiscoverFeaturedView {
            loading: (list.loading || !present) && list.error.is_none(),
            item: None,
        };
    };
    let item = read_featured_track(store, id)
        .or_else(|| read_featured_playlist(store, id))
        .or_else(|| read_featured_user(store, id));
    DiscoverFeaturedView {
        loading: false,
        item,
    }
}

fn read_featured_track(store: &Store, urn: &str) -> Option<DiscoverFeaturedItem> {
    let v = store.get(&format!("{TRACK_FAMILY}{urn}"))?.value;
    let title = non_empty(v.pointer("/display/title").and_then(Value::as_str))
        .or_else(|| non_empty(v.get("title").and_then(Value::as_str)))?;
    let artist = non_empty(v.pointer("/display/artist_line").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/username").and_then(Value::as_str)))
        .unwrap_or_default();
    let artist_urn = non_empty(v.pointer("/user/urn").and_then(Value::as_str));
    let artist_route = crate::ui_collection::helpers::track_artist_route(&v);
    let cover_raw = non_empty(v.get("artwork_url").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str)));
    let genre = non_empty(v.get("genre").and_then(Value::as_str));
    let plays = v.get("playback_count").and_then(Value::as_u64).unwrap_or(0);
    let has_video = v
        .get("videos")
        .and_then(Value::as_array)
        .is_some_and(|a| !a.is_empty());
    Some(DiscoverFeaturedItem::Track {
        urn: urn.to_owned(),
        title,
        artist,
        artist_urn,
        artist_route,
        cover_raw,
        genre,
        plays,
        rating: read_rating(store, urn),
        has_video,
    })
}

fn read_featured_playlist(store: &Store, urn: &str) -> Option<DiscoverFeaturedItem> {
    let v = store.get(&format!("{PLAYLIST_FAMILY}{urn}"))?.value;
    let title = non_empty(v.get("title").and_then(Value::as_str))?;
    let author = non_empty(v.pointer("/user/username").and_then(Value::as_str));
    let author_urn = non_empty(v.pointer("/user/urn").and_then(Value::as_str));
    let cover_raw = non_empty(v.get("artwork_url").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str)));
    let track_count = v.get("track_count").and_then(Value::as_u64).unwrap_or(0);
    let likes = v.get("likes_count").and_then(Value::as_u64).unwrap_or(0);
    let track_urns = v
        .get("tracks")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|t| t.get("urn").and_then(Value::as_str).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    Some(DiscoverFeaturedItem::Playlist {
        urn: urn.to_owned(),
        title,
        author,
        author_urn,
        cover_raw,
        track_count,
        likes,
        track_urns,
    })
}

fn read_featured_user(store: &Store, urn: &str) -> Option<DiscoverFeaturedItem> {
    let v = store.get(&format!("{USER_FAMILY}{urn}"))?.value;
    let username = non_empty(v.get("username").and_then(Value::as_str))?;
    let avatar_raw = non_empty(v.get("avatar_url").and_then(Value::as_str));
    let followers = v.get("followers_count").and_then(Value::as_u64);
    Some(DiscoverFeaturedItem::User {
        urn: urn.to_owned(),
        username,
        avatar_raw,
        followers,
    })
}
