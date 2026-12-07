use sc_app::Store;
use sc_library::{ClusterId, ListKey};
use sc_player::QueueContextKind;
use serde_json::Value;

use super::build_hero::{is_locked_value, read_track_value};
use super::types_lists::{
    TrackFavoriterItem, TrackNeighborCardItem, TrackRelatedItem, TrackSimilarCardItem,
    TrackSimilarClusterView, TrackSimilarView, TrackSleeveView, TrackUploaderView,
};
use crate::ui_collection::helpers::non_empty;
use crate::ui_home::display::read_rating;
use crate::ui_library::layout::read_list;

fn parse_cluster_id(raw: &str) -> Option<ClusterId> {
    serde_json::from_value(Value::String(raw.to_owned())).ok()
}

pub(crate) fn read_clusters(
    store: &Store,
    key: &ListKey,
) -> (bool, Vec<TrackSimilarClusterView>, Vec<String>, bool) {
    let list = read_list(store, key);
    let raw_clusters = list
        .page
        .as_ref()
        .and_then(|v| v.get("clusters").and_then(Value::as_array))
        .cloned()
        .unwrap_or_default();

    let mut clusters = Vec::new();
    let mut wave_urns: Vec<String> = Vec::new();
    for raw in raw_clusters {
        let Some(id) = raw
            .get("id")
            .and_then(Value::as_str)
            .and_then(parse_cluster_id)
        else {
            continue;
        };
        let raw_tracks: Vec<String> = raw
            .get("tracks")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        let raw_neighbors = raw
            .get("neighbors")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        if id == ClusterId::Wave || (wave_urns.is_empty() && raw_neighbors.is_empty()) {
            wave_urns = raw_tracks.clone();
        }

        let neighbors: Vec<TrackNeighborCardItem> = raw_neighbors
            .into_iter()
            .filter_map(|n| {
                let artist_id = non_empty(n.get("artistId").and_then(Value::as_str))?;
                let artist_name = non_empty(n.get("artistName").and_then(Value::as_str))?;
                let avatar_url = non_empty(n.get("avatarUrl").and_then(Value::as_str));
                let track_urn = non_empty(n.get("trackUrn").and_then(Value::as_str))?;
                let tv = read_track_value(store, &track_urn)?;
                let track_title = non_empty(tv.pointer("/display/title").and_then(Value::as_str))
                    .or_else(|| non_empty(tv.get("title").and_then(Value::as_str)))
                    .unwrap_or_default();
                let artwork_url = non_empty(tv.get("artwork_url").and_then(Value::as_str))
                    .or_else(|| avatar_url.clone());
                Some(TrackNeighborCardItem {
                    artist_id,
                    artist_name,
                    avatar_url,
                    track_urn,
                    track_title,
                    artwork_url,
                })
            })
            .collect();

        let tracks: Vec<TrackSimilarCardItem> = raw_tracks
            .iter()
            .filter_map(|t_urn| read_similar_card(store, t_urn))
            .collect();

        if !tracks.is_empty() || !neighbors.is_empty() {
            clusters.push(TrackSimilarClusterView {
                id,
                tracks,
                neighbors,
            });
        }
    }

    let can_play_wave = wave_urns
        .iter()
        .any(|u| read_track_value(store, u).is_some_and(|v| !is_locked_value(&v)));
    let loading = list.loading && clusters.is_empty();
    (loading, clusters, wave_urns, can_play_wave)
}

pub fn build_similar(store: &Store, urn: &str) -> TrackSimilarView {
    let key = ListKey::SimilarWave {
        urn: urn.to_owned(),
    };
    let (loading, clusters, wave_urns, can_play_wave) = read_clusters(store, &key);

    let now = store.get(sc_player::NOW_KEY);
    let current = now
        .as_ref()
        .and_then(|s| s.value.get("track").and_then(Value::as_str));
    let playing = now
        .as_ref()
        .and_then(|s| s.value.get("playing").and_then(Value::as_bool))
        .unwrap_or(false);
    let similar_ctx = store.get(sc_player::QUEUE_KEY).is_some_and(|s| {
        s.value
            .pointer("/context/kind")
            .and_then(Value::as_str)
            .is_some_and(|k| {
                k == "similar" || k == format!("{:?}", QueueContextKind::Similar).to_lowercase()
            })
    });
    let wave_playing =
        playing && similar_ctx && current.is_some_and(|cur| wave_urns.iter().any(|u| u == cur));

    TrackSimilarView {
        urn: Some(urn.to_owned()),
        loading,
        wave_playing,
        can_play_wave,
        clusters,
    }
}

pub fn build_sleeve(store: &Store, urn: &str) -> TrackSleeveView {
    let track_val = read_track_value(store, urn);
    let uploader = track_val.as_ref().and_then(|v| {
        let u_urn = non_empty(v.pointer("/user/urn").and_then(Value::as_str))?;
        let profile = store
            .get(&format!("user:{u_urn}"))
            .map(|s| (*s.value).clone());
        let src = profile.as_ref().unwrap_or(v);
        let username = non_empty(src.get("username").and_then(Value::as_str))
            .or_else(|| non_empty(v.pointer("/user/username").and_then(Value::as_str)))
            .unwrap_or_default();
        let avatar_url = non_empty(src.get("avatar_url").and_then(Value::as_str))
            .or_else(|| non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str)));
        let followers_count = src
            .get("followers_count")
            .and_then(Value::as_u64)
            .or_else(|| v.pointer("/user/followers_count").and_then(Value::as_u64));
        let track_count = src
            .get("track_count")
            .and_then(Value::as_u64)
            .or_else(|| v.pointer("/user/track_count").and_then(Value::as_u64));
        Some(TrackUploaderView {
            urn: u_urn,
            username,
            avatar_url,
            followers_count,
            track_count,
        })
    });

    let fav_list = read_list(
        store,
        &ListKey::Favoriters {
            urn: urn.to_owned(),
        },
    );
    let favoriters: Vec<TrackFavoriterItem> = fav_list
        .items
        .iter()
        .take(8)
        .filter_map(|u_urn| {
            let u = store.get(&format!("user:{u_urn}"))?.value;
            let username = non_empty(u.get("username").and_then(Value::as_str))?;
            let avatar_url = non_empty(u.get("avatar_url").and_then(Value::as_str));
            Some(TrackFavoriterItem {
                urn: u_urn.clone(),
                username,
                avatar_url,
            })
        })
        .collect();
    let total_likes = track_val
        .as_ref()
        .and_then(|v| {
            v.get("favoritings_count")
                .and_then(Value::as_u64)
                .or_else(|| v.get("likes_count").and_then(Value::as_u64))
        })
        .unwrap_or(fav_list.items.len() as u64);
    let favoriters_extra = total_likes
        .saturating_sub(favoriters.len() as u64)
        .min(u64::from(u32::MAX)) as u32;

    let rel_list = read_list(
        store,
        &ListKey::Related {
            urn: urn.to_owned(),
            limit: 10,
        },
    );
    let related: Vec<TrackRelatedItem> = rel_list
        .items
        .iter()
        .filter_map(|r_urn| read_related_item(store, r_urn))
        .collect();

    TrackSleeveView {
        urn: Some(urn.to_owned()),
        selection_key: Some(crate::ui_selection::selection_slice_key(&format!(
            "track:{urn}:related"
        ))),
        uploader,
        favoriters,
        favoriters_extra,
        related_loading: rel_list.loading && related.is_empty(),
        related,
    }
}

fn read_similar_card(store: &Store, urn: &str) -> Option<TrackSimilarCardItem> {
    let v = read_track_value(store, urn)?;
    let title = non_empty(v.pointer("/display/title").and_then(Value::as_str))
        .or_else(|| non_empty(v.get("title").and_then(Value::as_str)))
        .unwrap_or_default();
    let artist = non_empty(v.pointer("/display/artistLine").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/username").and_then(Value::as_str)))
        .unwrap_or_default();
    let artist_target = non_empty(
        v.pointer("/enrichment/primary_artist/id")
            .and_then(Value::as_str),
    )
    .map(|id| format!("/artist/{id}"))
    .or_else(|| {
        non_empty(v.pointer("/user/urn").and_then(Value::as_str)).map(|u| format!("/user/{u}"))
    });
    let artwork_url = non_empty(v.get("artwork_url").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str)));
    let duration_ms = v.get("duration").and_then(Value::as_u64).unwrap_or(0);
    let locked = is_locked_value(&v);
    let has_video = v
        .get("videos")
        .and_then(Value::as_array)
        .is_some_and(|a| !a.is_empty());
    let reaction = store.get(&format!("reaction:{urn}"));
    let liked = reaction
        .as_ref()
        .and_then(|s| s.value.get("liked").and_then(Value::as_bool))
        .unwrap_or(false);
    let superliked = reaction
        .as_ref()
        .and_then(|s| s.value.get("superliked").and_then(Value::as_bool))
        .unwrap_or(false);
    Some(TrackSimilarCardItem {
        urn: urn.to_owned(),
        title,
        artist,
        artist_target,
        artwork_url,
        duration_ms,
        locked,
        has_video,
        rating: read_rating(store, urn),
        liked,
        superliked,
    })
}

fn read_related_item(store: &Store, urn: &str) -> Option<TrackRelatedItem> {
    let card = read_similar_card(store, urn)?;
    let plays =
        read_track_value(store, urn).and_then(|v| v.get("playback_count").and_then(Value::as_u64));
    Some(TrackRelatedItem {
        urn: card.urn,
        title: card.title,
        artist: card.artist,
        artist_target: card.artist_target,
        artwork_url: card.artwork_url,
        duration_ms: card.duration_ms,
        plays,
        locked: card.locked,
        has_video: card.has_video,
        rating: card.rating,
    })
}
