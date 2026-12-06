use sc_app::Store;
use sc_library::{ListKey, SearchMode, TRACK_FAMILY};
use serde_json::Value;

use super::build::is_track_locked;
use super::build_atlas::canonical_key;
use super::types::{DiscoverAtlasView, DiscoverTerritoryTrack, DiscoverTerritoryView};
use crate::ui_collection::helpers::non_empty;
use crate::ui_home::display::read_rating;
use crate::ui_library::layout::read_list;

pub(crate) const TERRITORY_DISPLAY: usize = 4;

pub(crate) fn build_territory(store: &Store, atlas: &DiscoverAtlasView) -> DiscoverTerritoryView {
    let Some(node) = atlas
        .active_genre
        .as_deref()
        .and_then(|k| atlas.nodes.iter().find(|n| n.key == k))
        .or_else(|| atlas.nodes.first())
    else {
        return DiscoverTerritoryView::default();
    };
    let (loading, error, urns) = if node.in_taste {
        let list = read_list(store, &ListKey::DiscoverFeed);
        let urns = find_feed_tracks(list.page.as_ref(), &node.key);
        (
            list.loading && urns.is_empty(),
            list.error.is_some() && urns.is_empty(),
            urns,
        )
    } else {
        let key = vibe_key(&node.query);
        let present = store.get(&key.family_key()).is_some();
        let list = read_list(store, &key);
        let empty = list.items.is_empty();
        (
            (list.loading || list.fetching || !present) && empty && list.error.is_none(),
            list.error.is_some() && empty,
            list.items,
        )
    };
    let mut items = Vec::with_capacity(TERRITORY_DISPLAY);
    let mut can_play = false;
    for urn in &urns {
        if let Some(tr) = read_territory_track(store, urn) {
            if !tr.locked {
                can_play = true;
            }
            if items.len() < TERRITORY_DISPLAY {
                items.push(tr);
            }
        }
    }
    DiscoverTerritoryView {
        genre_key: node.key.clone(),
        label: node.label.clone(),
        color: node.color.clone(),
        energy: node.energy,
        energy_band: node.energy_band,
        in_taste: node.in_taste,
        loading,
        error,
        can_play,
        items,
    }
}

pub(crate) fn vibe_key(query: &str) -> ListKey {
    ListKey::SearchTracks {
        mode: SearchMode::Vibe,
        q: query.to_owned(),
        user: None,
    }
}

fn find_feed_tracks(page: Option<&Value>, key: &str) -> Vec<String> {
    page.and_then(|p| p.get("genres"))
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter().find(|g| {
                g.get("genre")
                    .and_then(Value::as_str)
                    .is_some_and(|name| canonical_key(name) == key)
            })
        })
        .and_then(|g| g.get("tracks"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn read_territory_track(store: &Store, urn: &str) -> Option<DiscoverTerritoryTrack> {
    let v = store.get(&format!("{TRACK_FAMILY}{urn}"))?.value;
    let title = non_empty(v.pointer("/display/title").and_then(Value::as_str))
        .or_else(|| non_empty(v.get("title").and_then(Value::as_str)))?;
    let artist = non_empty(v.pointer("/display/artistLine").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/username").and_then(Value::as_str)))
        .unwrap_or_default();
    let artist_urn = non_empty(v.pointer("/user/urn").and_then(Value::as_str));
    let cover_raw = non_empty(v.get("artwork_url").and_then(Value::as_str))
        .or_else(|| non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str)));
    let duration_ms = v.get("duration").and_then(Value::as_u64).unwrap_or(0);
    let has_video = v
        .get("videos")
        .and_then(Value::as_array)
        .is_some_and(|a| !a.is_empty());
    Some(DiscoverTerritoryTrack {
        urn: urn.to_owned(),
        title,
        artist,
        artist_urn,
        cover_raw,
        duration_ms,
        rating: read_rating(store, urn),
        has_video,
        locked: is_track_locked(&v),
    })
}
