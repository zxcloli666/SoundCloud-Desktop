use sc_app::Store;
use sc_library::{
    Artist, ArtistRole, ListKey, TracksSort, group_albums_by_year, group_tracks_by_year,
};
use sc_model::Track;
use sc_player::QueueContextKind;
use scd_settings::DesktopSettings;
use serde_json::Value;

use super::snap::read_artist_albums;
use super::types::{
    ArtistAlbumCardItem, ArtistAlbumsView, ArtistCoversView, ArtistPlayView, ArtistRelatedItem,
    ArtistRelatedView, ArtistSnippetsView, ArtistTabId, ArtistTabItem, ArtistTabsView,
    ArtistTracksView, ArtistTracksViewMode, ArtistWaveView, ArtistYearAlbumsGroup,
    ArtistYearTracksGroup,
};
use crate::ui_collection::CollectionTrackItem;
use crate::ui_collection::helpers::{non_empty, read_collection_track, unique_keys};
use crate::ui_library::layout::{read_list, read_slice};
use crate::ui_track::build_lists::read_clusters;

pub fn build_tabs(
    artist: Option<&Artist>,
    covers_count: usize,
    active: ArtistTabId,
    sort: TracksSort,
    view: ArtistTracksViewMode,
) -> ArtistTabsView {
    let Some(artist) = artist else {
        return ArtistTabsView {
            active,
            tabs: Vec::new(),
            sort,
            view,
        };
    };
    let mut tabs = vec![ArtistTabItem {
        id: ArtistTabId::Tracks,
        count: Some(artist.track_count_primary),
    }];
    if artist.track_count_featured > 0 {
        tabs.push(ArtistTabItem {
            id: ArtistTabId::Appears,
            count: Some(artist.track_count_featured),
        });
    }
    if artist.snippet_count > 0 {
        tabs.push(ArtistTabItem {
            id: ArtistTabId::Snippets,
            count: Some(artist.snippet_count),
        });
    }
    if covers_count > 0 {
        tabs.push(ArtistTabItem {
            id: ArtistTabId::Covers,
            count: Some(covers_count as u32),
        });
    }
    tabs.push(ArtistTabItem {
        id: ArtistTabId::Albums,
        count: Some(artist.album_count),
    });
    tabs.push(ArtistTabItem {
        id: ArtistTabId::Related,
        count: Some(artist.related_artists.len() as u32),
    });
    tabs.push(ArtistTabItem {
        id: ArtistTabId::About,
        count: None,
    });
    ArtistTabsView {
        active,
        tabs,
        sort,
        view,
    }
}

pub fn build_tracks(
    store: &Store,
    id: &str,
    role: ArtistRole,
    sort: TracksSort,
    view: ArtistTracksViewMode,
) -> ArtistTracksView {
    let fetch_sort = match view {
        ArtistTracksViewMode::Years => TracksSort::Recent,
        ArtistTracksViewMode::List => sort,
    };
    let key = ListKey::ArtistTracks {
        id: id.to_owned(),
        role,
        sort: fetch_sort,
    };
    let list = read_list(store, &key);
    let keys = unique_keys(&list.items);
    let mut available = Vec::new();
    let mut wanted = Vec::new();
    let mut raw_available: Vec<Track> = Vec::new();
    let mut total_duration_ms = 0u64;

    for (urn, row_key) in list.items.iter().zip(keys) {
        let item = read_collection_track(store, urn, row_key, false);
        total_duration_ms += item.duration_ms;
        if item.wanted {
            wanted.push(item);
        } else {
            if let Some(slice) = store.get(&format!("track:{urn}"))
                && let Ok(track) = serde_json::from_value::<Track>((*slice.value).clone())
            {
                raw_available.push(track);
            }
            available.push(item);
        }
    }

    let (year_buckets, tagged_years) = if view == ArtistTracksViewMode::Years {
        let by_urn: std::collections::HashMap<&str, &CollectionTrackItem> =
            available.iter().map(|t| (t.urn.as_str(), t)).collect();
        let groups = group_tracks_by_year(&raw_available);
        let tagged = groups.iter().filter(|g| g.year.is_some()).count();
        let buckets = groups
            .into_iter()
            .map(|g| {
                let items: Vec<CollectionTrackItem> = g
                    .urns
                    .iter()
                    .filter_map(|u| by_urn.get(u.as_str()).map(|item| (*item).clone()))
                    .collect();
                let duration_ms = items.iter().map(|t| t.duration_ms).sum();
                ArtistYearTracksGroup {
                    year: g.year,
                    duration_ms,
                    items,
                }
            })
            .filter(|g| !g.items.is_empty())
            .collect();
        (buckets, tagged)
    } else {
        (Vec::new(), 0)
    };

    let total_count = available.len() + wanted.len();
    ArtistTracksView {
        id: id.to_owned(),
        selection_key: Some(crate::ui_selection::selection_slice_key(&format!(
            "artist:{id}:tracks"
        ))),
        role,
        view,
        loading: list.loading && list.items.is_empty(),
        error: list.error_message(),
        available,
        wanted,
        year_buckets,
        total_count,
        total_duration_ms,
        tagged_years,
    }
}

pub fn build_snippets(store: &Store, id: &str, sort: TracksSort) -> ArtistSnippetsView {
    let key = ListKey::ArtistSnippets {
        id: id.to_owned(),
        sort,
    };
    let list = read_list(store, &key);
    let keys = unique_keys(&list.items);
    let mut tracks = Vec::with_capacity(list.items.len());
    let mut total_duration_ms = 0u64;
    for (urn, row_key) in list.items.iter().zip(keys) {
        let item = read_collection_track(store, urn, row_key, false);
        if !item.wanted {
            total_duration_ms += item.duration_ms;
            tracks.push(item);
        }
    }
    let total_count = tracks.len();
    ArtistSnippetsView {
        id: id.to_owned(),
        selection_key: Some(crate::ui_selection::selection_slice_key(&format!(
            "artist:{id}:snippets"
        ))),
        sort,
        loading: list.loading && list.items.is_empty(),
        fetching_more: list.loading_more,
        more: list.more,
        error: list.error_message(),
        tracks,
        total_count,
        total_duration_ms,
    }
}

pub fn build_covers(store: &Store, id: &str) -> ArtistCoversView {
    let key = ListKey::ArtistCovers { id: id.to_owned() };
    let list = read_list(store, &key);
    let keys = unique_keys(&list.items);
    let tracks = list
        .items
        .iter()
        .zip(keys)
        .map(|(urn, row_key)| read_collection_track(store, urn, row_key, false))
        .filter(|item| !item.wanted)
        .collect();
    ArtistCoversView {
        id: id.to_owned(),
        selection_key: Some(crate::ui_selection::selection_slice_key(&format!(
            "artist:{id}:covers"
        ))),
        loading: list.loading && list.items.is_empty(),
        error: list.error_message(),
        tracks,
    }
}

pub fn build_albums(store: &Store, id: &str) -> ArtistAlbumsView {
    let list = read_list(store, &ListKey::ArtistAlbums { id: id.to_owned() });
    let albums = read_artist_albums(&list);
    let total = albums.len();
    let buckets = group_albums_by_year(&albums)
        .into_iter()
        .map(|group| ArtistYearAlbumsGroup {
            year: group.year,
            items: group
                .albums
                .into_iter()
                .map(|a| {
                    let album_id = non_empty(a.album_id.as_deref())
                        .or_else(|| non_empty(Some(a.id.as_str())));
                    let sc_playlist_urn = non_empty(a.sc_playlist_urn.as_deref());
                    let route = if let Some(aid) = &album_id {
                        format!("/album/{}", crate::ui_search::encode_uri(aid))
                    } else if let Some(urn) = &sc_playlist_urn {
                        format!("/playlist/{}", crate::ui_search::encode_uri(urn))
                    } else {
                        String::new()
                    };
                    let key_id = album_id
                        .clone()
                        .or_else(|| sc_playlist_urn.clone())
                        .unwrap_or_else(|| a.id.clone());
                    ArtistAlbumCardItem {
                        id: key_id,
                        album_id,
                        sc_playlist_urn,
                        route,
                        title: a.title,
                        kind: if a.kind.trim().is_empty() {
                            "album".to_owned()
                        } else {
                            a.kind.to_lowercase()
                        },
                        release_year: a.release_year,
                        cover_raw: non_empty(a.cover_url.as_deref()),
                        role: a.role,
                        available_track_count: a.available_track_count,
                        total_track_count: a.total_track_count,
                    }
                })
                .collect(),
        })
        .collect();
    ArtistAlbumsView {
        id: id.to_owned(),
        loading: list.loading && total == 0,
        error: list.error_message(),
        total,
        buckets,
    }
}

pub fn build_related(id: &str, artist: Option<&Artist>) -> ArtistRelatedView {
    let Some(artist) = artist else {
        return ArtistRelatedView {
            id: id.to_owned(),
            items: Vec::new(),
        };
    };
    let max_weight = artist
        .related_artists
        .iter()
        .map(|r| r.weight)
        .fold(1.0_f64, f64::max);
    let items = artist
        .related_artists
        .iter()
        .map(|r| {
            let pct = ((r.weight / max_weight).clamp(0.08, 1.0) * 100.0).round() as u32;
            ArtistRelatedItem {
                id: r.id.clone(),
                name: r.name.clone(),
                country: non_empty(r.country.as_deref()),
                avatar_raw: non_empty(r.avatar_url.as_deref()),
                affinity_pct: pct,
            }
        })
        .collect();
    ArtistRelatedView {
        id: id.to_owned(),
        items,
    }
}

pub fn build_wave_and_play(
    store: &Store,
    id: &str,
    artist_name: &str,
    playable_urns: &[String],
) -> (ArtistWaveView, ArtistPlayView) {
    let wave_key = ListKey::ArtistWave { id: id.to_owned() };
    let (loading, clusters, wave_urns, can_play_wave) = read_clusters(store, &wave_key);
    let desktop = read_slice::<DesktopSettings>(store, scd_settings::SLICE_KEY);

    let now = store.get(sc_player::NOW_KEY);
    let current = now
        .as_ref()
        .and_then(|s| s.value.get("track").and_then(Value::as_str))
        .filter(|s| !s.is_empty());
    let playing = now
        .as_ref()
        .and_then(|s| s.value.get("playing").and_then(Value::as_bool))
        .unwrap_or(false);

    let on_artist_wave = current.is_some() && is_on_artist_wave(store, id);

    let in_tracks = current.is_some_and(|cur| playable_urns.iter().any(|u| u == cur));
    let wave_view = ArtistWaveView {
        artist_id: id.to_owned(),
        artist_name: artist_name.to_owned(),
        collapsed: desktop.artist_wave_collapsed,
        loading,
        clusters,
    };
    let play_view = ArtistPlayView {
        playing_all: playing && in_tracks && !on_artist_wave,
        paused_all: !playing && in_tracks && !on_artist_wave,
        can_play_all: !playable_urns.is_empty(),
        wave_playing: playing && on_artist_wave,
        wave_paused: !playing && on_artist_wave,
        can_play_wave: can_play_wave && !wave_urns.is_empty(),
    };
    (wave_view, play_view)
}

fn queue_is_artist_wave(value: &Value, id: &str) -> bool {
    let kind_match = value
        .pointer("/context/kind")
        .and_then(Value::as_str)
        .is_some_and(|k| {
            k == "artist_wave"
                || k.eq_ignore_ascii_case(&format!("{:?}", QueueContextKind::ArtistWave))
        });
    let id_match = value
        .pointer("/context/id")
        .and_then(Value::as_str)
        .is_some_and(|cid| cid == id);
    kind_match && id_match
}

pub fn is_on_artist_wave(store: &Store, id: &str) -> bool {
    store
        .get(sc_player::QUEUE_KEY)
        .is_some_and(|s| queue_is_artist_wave(&s.value, id))
}

#[cfg(test)]
mod tests {
    use super::queue_is_artist_wave;
    use serde_json::json;

    #[test]
    fn queue_is_artist_wave_matches_context_kind_and_artist_id() {
        let wave = json!({ "context": { "kind": "artist_wave", "id": "42" } });
        assert!(queue_is_artist_wave(&wave, "42"));
        assert!(!queue_is_artist_wave(&wave, "99"));
        let tracks = json!({ "context": { "kind": "artist_tracks", "id": "42" } });
        assert!(!queue_is_artist_wave(&tracks, "42"));
    }
}
