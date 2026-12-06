use sc_app::Store;
use sc_library::{ListKey, genre_color, parse_tags};
use sc_model::Track;
use serde_json::Value;

use super::types::{TrackHeroView, TrackLinkItem, TrackPrimaryArtist};
use crate::ui_collection::helpers::non_empty;
use crate::ui_home::display::read_rating;
use crate::ui_library::layout::read_list;

fn track_saved_offline(store: &Store, urn: &str) -> bool {
    store
        .get(sc_cache::SAVED_KEY)
        .and_then(|s| s.value.get("urns").and_then(Value::as_array).cloned())
        .is_some_and(|arr| arr.iter().any(|item| item.as_str() == Some(urn)))
}

pub fn read_track_value(store: &Store, urn: &str) -> Option<Value> {
    store
        .get(&format!("track:{urn}"))
        .map(|s| (*s.value).clone())
}

pub fn read_track(store: &Store, urn: &str) -> Option<Track> {
    let value = read_track_value(store, urn)?;
    serde_json::from_value(value).ok()
}

pub fn my_urn(store: &Store) -> Option<String> {
    store.get(sc_auth::SLICE_KEY).and_then(|s| {
        s.value
            .pointer("/user/urn")
            .and_then(Value::as_str)
            .filter(|u| !u.is_empty())
            .map(str::to_owned)
    })
}

pub fn build_hero(store: &Store, urn: &str) -> TrackHeroView {
    let list = read_list(
        store,
        &ListKey::Track {
            urn: urn.to_owned(),
        },
    );
    let Some(v) = read_track_value(store, urn) else {
        let error = list.error_message();
        return TrackHeroView {
            urn: Some(urn.to_owned()),
            loaded: false,
            loading: list.loading || error.is_none(),
            error,
            offline_copy: track_saved_offline(store, urn),
            ..Default::default()
        };
    };

    let raw_title = non_empty(v.get("title").and_then(Value::as_str)).unwrap_or_default();
    let title = non_empty(v.pointer("/display/title").and_then(Value::as_str))
        .unwrap_or_else(|| raw_title.clone());
    let cover_url = non_empty(v.get("artwork_url").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str)));
    let permalink_url = non_empty(v.get("permalink_url").and_then(Value::as_str));
    let genre = non_empty(v.get("genre").and_then(Value::as_str));
    let glow = genre
        .as_deref()
        .and_then(genre_color)
        .map(|c| vec![c])
        .unwrap_or_default();

    let album_title = non_empty(v.pointer("/enrichment/album/title").and_then(Value::as_str));
    let album_target = v
        .pointer("/enrichment/album/id")
        .and_then(|raw| {
            raw.as_str()
                .map(str::to_owned)
                .or_else(|| raw.as_u64().map(|n| n.to_string()))
        })
        .filter(|s| !s.trim().is_empty())
        .map(|id| format!("/album/{id}"));
    let year = v
        .get("release_year")
        .and_then(Value::as_u64)
        .or_else(|| {
            v.pointer("/enrichment/release_year")
                .and_then(Value::as_u64)
        })
        .or_else(|| v.pointer("/enrichment/album/year").and_then(Value::as_u64))
        .and_then(|y| u32::try_from(y).ok());

    let duration_ms = v.get("duration").and_then(Value::as_u64).unwrap_or(0);
    let full_duration_ms = v
        .get("full_duration")
        .and_then(Value::as_u64)
        .filter(|&d| d > 0 && d != duration_ms);

    let locked = is_locked_value(&v);
    let wanted = v
        .pointer("/enrichment/availability")
        .and_then(Value::as_str)
        .is_some_and(|a| a == "wanted");
    let playable = !locked && !wanted;

    let user_urn = non_empty(v.pointer("/user/urn").and_then(Value::as_str));
    let is_owner = my_urn(store)
        .as_deref()
        .zip(user_urn.as_deref())
        .is_some_and(|(me, owner)| me == owner);
    let sharing =
        non_empty(v.get("sharing").and_then(Value::as_str)).unwrap_or_else(|| "public".to_owned());

    let rating = read_rating(store, urn);
    let has_video = v
        .get("videos")
        .and_then(Value::as_array)
        .is_some_and(|arr| !arr.is_empty());

    let (primary_artist, feat_artists, remixers, producers, uploader) = build_artists(&v);
    let description = non_empty(v.get("description").and_then(Value::as_str));
    let tags = v
        .get("tag_list")
        .and_then(Value::as_str)
        .map(parse_tags)
        .unwrap_or_default();

    TrackHeroView {
        urn: Some(urn.to_owned()),
        loaded: true,
        loading: false,
        error: None,
        offline_copy: track_saved_offline(store, urn),
        title,
        raw_title,
        cover_url,
        permalink_url,
        genre,
        year,
        album_title,
        album_target,
        glow,
        duration_ms,
        full_duration_ms,
        locked,
        playable,
        is_owner,
        sharing,
        rating,
        has_video,
        primary_artist,
        feat_artists,
        remixers,
        producers,
        uploader,
        description,
        tags,
    }
}

pub fn is_locked_value(v: &Value) -> bool {
    let policy = v.get("policy").and_then(Value::as_str);
    let access = v.get("access").and_then(Value::as_str);
    matches!(policy, Some("BLOCK" | "SNIP")) || matches!(access, Some("blocked" | "preview"))
}

fn build_artists(
    v: &Value,
) -> (
    TrackPrimaryArtist,
    Vec<TrackLinkItem>,
    Vec<TrackLinkItem>,
    Vec<TrackLinkItem>,
    Option<TrackLinkItem>,
) {
    let user_name =
        non_empty(v.pointer("/user/username").and_then(Value::as_str)).unwrap_or_default();
    let user_urn = non_empty(v.pointer("/user/urn").and_then(Value::as_str));
    let user_avatar = non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str));
    let user_target = user_urn.as_ref().map(|u| format!("/user/{u}"));

    let primary_id = non_empty(
        v.pointer("/enrichment/primary_artist/id")
            .and_then(Value::as_str),
    );
    let primary_name = non_empty(
        v.pointer("/enrichment/primary_artist/name")
            .and_then(Value::as_str),
    );
    let primary_avatar = non_empty(
        v.pointer("/enrichment/primary_artist/avatar_url")
            .and_then(Value::as_str),
    );
    let enriched = v.pointer("/enrichment/state").and_then(Value::as_str) == Some("enriched")
        || primary_id.is_some();
    let confidence = v.pointer("/enrichment/confidence").and_then(Value::as_f64);
    let verified = enriched && confidence.unwrap_or(0.0) >= 0.7;
    let upload_kind = non_empty(v.pointer("/enrichment/upload_kind").and_then(Value::as_str))
        .filter(|k| k != "official");

    let display_names: Vec<String> = v
        .pointer("/display/artistNames")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(|x| non_empty(x.as_str())).collect())
        .unwrap_or_default();

    let main_name = primary_name
        .or_else(|| display_names.first().cloned())
        .unwrap_or_else(|| user_name.clone());
    let main_target = primary_id
        .as_ref()
        .map(|id| format!("/artist/{id}"))
        .or_else(|| user_target.clone());

    let primary = TrackPrimaryArtist {
        name: main_name.clone(),
        avatar_url: primary_avatar.or(user_avatar),
        target: main_target,
        enriched,
        verified,
        confidence,
        upload_kind,
    };

    let mut feat = Vec::new();
    let mut remixers = Vec::new();
    let mut producers = Vec::new();
    if let Some(parts) = v
        .pointer("/enrichment/participants")
        .and_then(Value::as_array)
    {
        for p in parts {
            let Some(name) = non_empty(
                p.pointer("/artist/name")
                    .and_then(Value::as_str)
                    .or_else(|| p.get("name").and_then(Value::as_str)),
            ) else {
                continue;
            };
            let target = non_empty(
                p.pointer("/artist/id")
                    .and_then(Value::as_str)
                    .or_else(|| p.get("id").and_then(Value::as_str)),
            )
            .map(|id| format!("/artist/{id}"));
            let item = TrackLinkItem { name, target };
            match p.get("role").and_then(Value::as_str) {
                Some("featured") => feat.push(item),
                Some("remixer") => remixers.push(item),
                Some("producer") => producers.push(item),
                _ => {}
            }
        }
    }
    if feat.is_empty() && display_names.len() > 1 {
        for name in display_names.into_iter().skip(1) {
            feat.push(TrackLinkItem { name, target: None });
        }
    }

    let uploader = (!user_name.is_empty() && user_name.to_lowercase() != main_name.to_lowercase())
        .then_some(TrackLinkItem {
            name: user_name,
            target: user_target,
        });

    (primary, feat, remixers, producers, uploader)
}
