use sc_app::Store;
use sc_library::{ClusterId, ListKey, TRACK_FAMILY};
use serde_json::Value;

use super::build_catalog::{read_album_value, read_artist_value};
use super::types::{
    DiscoverSpotlightItem, DiscoverStationTab, DiscoverStationTrack, DiscoverStationsView,
};
use crate::ui_collection::helpers::non_empty;
use crate::ui_home::display::read_rating;
use crate::ui_library::layout::read_list;

const STATION_TRACK_CAP: usize = 12;

pub(crate) fn build_stations(
    store: &Store,
    preferred: Option<DiscoverStationTab>,
) -> DiscoverStationsView {
    let wave_key = ListKey::HomeWave;
    let wave_present = store.get(&wave_key.family_key()).is_some();
    let wave_list = read_list(store, &wave_key);
    let spot_key = ListKey::DiscoverSpotlight { limit: None };
    let spot_present = store.get(&spot_key.family_key()).is_some();
    let spot_list = read_list(store, &spot_key);

    let clusters = wave_list
        .page
        .as_ref()
        .and_then(|p| p.get("clusters"))
        .and_then(Value::as_array);

    let spotlight = read_spotlight_items(spot_list.page.as_ref());

    let ordered_tabs = [
        (DiscoverStationTab::FreshDrops, ClusterId::FreshDrops),
        (DiscoverStationTab::SameVibe, ClusterId::SameVibe),
        (DiscoverStationTab::DeepCuts, ClusterId::DeepCuts),
        (DiscoverStationTab::CloseWorlds, ClusterId::Adjacent),
    ];

    let mut by_tab: Vec<(DiscoverStationTab, Vec<DiscoverStationTrack>)> = Vec::new();
    for (tab, cid) in ordered_tabs {
        let tracks = clusters
            .and_then(|arr| arr.iter().find(|c| cluster_id_matches(c, cid)))
            .map(|c| {
                let neighbors = c.get("neighbors").and_then(Value::as_array);
                read_station_tracks(store, c, neighbors)
            })
            .unwrap_or_default();
        if !tracks.is_empty() {
            by_tab.push((tab, tracks));
        }
    }

    let mut tabs: Vec<DiscoverStationTab> = by_tab.iter().map(|(t, _)| *t).collect();
    if !spotlight.is_empty() || spot_list.loading || !spot_present {
        tabs.push(DiscoverStationTab::Spotlight);
    }
    if tabs.is_empty() {
        tabs.push(DiscoverStationTab::FreshDrops);
        tabs.push(DiscoverStationTab::Spotlight);
    }

    let active_tab = preferred.filter(|t| tabs.contains(t)).unwrap_or(tabs[0]);

    let (loading, error, tracks, active_spotlight) = if active_tab == DiscoverStationTab::Spotlight
    {
        (
            (spot_list.loading || !spot_present)
                && spotlight.is_empty()
                && spot_list.error.is_none(),
            spot_list.error.is_some() && spotlight.is_empty(),
            Vec::new(),
            spotlight,
        )
    } else {
        let found = by_tab
            .into_iter()
            .find(|(t, _)| *t == active_tab)
            .map(|(_, trs)| trs)
            .unwrap_or_default();
        (
            (wave_list.loading || !wave_present) && found.is_empty() && wave_list.error.is_none(),
            wave_list.error.is_some() && found.is_empty(),
            found,
            Vec::new(),
        )
    };

    DiscoverStationsView {
        loading,
        error,
        tabs,
        active_tab,
        tracks,
        spotlight: active_spotlight,
    }
}

pub(crate) fn tab_cluster(tab: DiscoverStationTab) -> Option<ClusterId> {
    match tab {
        DiscoverStationTab::FreshDrops => Some(ClusterId::FreshDrops),
        DiscoverStationTab::SameVibe => Some(ClusterId::SameVibe),
        DiscoverStationTab::DeepCuts => Some(ClusterId::DeepCuts),
        DiscoverStationTab::CloseWorlds => Some(ClusterId::Adjacent),
        DiscoverStationTab::Spotlight => None,
    }
}

pub(crate) fn is_track_locked(v: &Value) -> bool {
    v.get("policy")
        .and_then(Value::as_str)
        .is_some_and(|p| p == "BLOCK" || p == "SNIP")
        || v.get("access")
            .and_then(Value::as_str)
            .is_some_and(|a| a == "blocked" || a == "preview")
}

pub(crate) fn cluster_id_matches(cluster: &Value, wanted: ClusterId) -> bool {
    let Some(raw) = cluster.get("id") else {
        return false;
    };
    let wire = match wanted {
        ClusterId::Wave => "wave",
        ClusterId::FreshDrops => "fresh_drops",
        ClusterId::SameVibe => "same_vibe",
        ClusterId::DeepCuts => "deep_cuts",
        ClusterId::Adjacent => "adjacent",
        ClusterId::Discover => "discover",
        ClusterId::TopArtists => "top_artists",
        _ => "",
    };
    raw.as_str() == Some(wire)
        || serde_json::from_value::<ClusterId>(raw.clone()).ok() == Some(wanted)
}

fn read_station_tracks(
    store: &Store,
    cluster: &Value,
    neighbors: Option<&Vec<Value>>,
) -> Vec<DiscoverStationTrack> {
    if let Some(nb) = neighbors.filter(|n| !n.is_empty()) {
        return nb
            .iter()
            .take(STATION_TRACK_CAP)
            .filter_map(|n| {
                let urn = n.get("trackUrn").and_then(Value::as_str)?.to_owned();
                let artist_id = non_empty(n.get("artistId").and_then(Value::as_str));
                let title = non_empty(n.get("artistName").and_then(Value::as_str))?;
                let cover_raw = non_empty(n.get("avatarUrl").and_then(Value::as_str));
                let track = store.get(&format!("{TRACK_FAMILY}{urn}")).map(|s| s.value);
                let subtitle = track
                    .as_ref()
                    .and_then(|v| {
                        non_empty(v.pointer("/display/title").and_then(Value::as_str))
                            .or_else(|| non_empty(v.get("title").and_then(Value::as_str)))
                    })
                    .unwrap_or_default();
                let duration_ms = track
                    .as_ref()
                    .and_then(|v| v.get("duration").and_then(Value::as_u64))
                    .unwrap_or(0);
                let has_video = track
                    .as_ref()
                    .and_then(|v| v.get("videos").and_then(Value::as_array))
                    .is_some_and(|a| !a.is_empty());
                let locked = track.as_ref().is_some_and(|v| is_track_locked(v));
                Some(DiscoverStationTrack {
                    rating: read_rating(store, &urn),
                    urn,
                    artist_id,
                    title,
                    subtitle,
                    cover_raw,
                    duration_ms,
                    has_video,
                    locked,
                })
            })
            .collect();
    }
    cluster
        .get("tracks")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .take(STATION_TRACK_CAP)
                .filter_map(|urn| {
                    let v = store.get(&format!("{TRACK_FAMILY}{urn}"))?.value;
                    let title = non_empty(v.pointer("/display/title").and_then(Value::as_str))
                        .or_else(|| non_empty(v.get("title").and_then(Value::as_str)))?;
                    let subtitle =
                        non_empty(v.pointer("/display/artistLine").and_then(Value::as_str))
                            .or_else(|| {
                                non_empty(v.pointer("/user/username").and_then(Value::as_str))
                            })
                            .unwrap_or_default();
                    let cover_raw = non_empty(v.get("artwork_url").and_then(Value::as_str))
                        .or_else(|| {
                            non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str))
                        });
                    let duration_ms = v.get("duration").and_then(Value::as_u64).unwrap_or(0);
                    let has_video = v
                        .get("videos")
                        .and_then(Value::as_array)
                        .is_some_and(|a| !a.is_empty());
                    Some(DiscoverStationTrack {
                        urn: urn.to_owned(),
                        artist_id: None,
                        title,
                        subtitle,
                        cover_raw,
                        duration_ms,
                        rating: read_rating(store, urn),
                        has_video,
                        locked: is_track_locked(&v),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn read_spotlight_items(page: Option<&Value>) -> Vec<DiscoverSpotlightItem> {
    page.and_then(|p| p.get("items"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|raw| match raw.get("kind").and_then(Value::as_str) {
                    Some("album") => Some(DiscoverSpotlightItem::Album {
                        album: read_album_value(raw.get("album")?)?,
                    }),
                    Some("artist") => Some(DiscoverSpotlightItem::Artist {
                        artist: read_artist_value(raw.get("artist")?)?,
                    }),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}
