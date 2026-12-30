use std::collections::HashSet;

use sc_app::Store;
use sc_library::{ClusterId, ListKey};
use scd_settings::{DesktopSettings, HomeShelfTab};

use super::display::{read_track, shelf_items};
use super::layout::{
    ClusterSnap, HomeStateSnap, ListSnap, QueueSnap, read_list, read_slice, tab_list_key,
};
use super::types::{
    HomeArchiveShelf, HomeArchiveView, HomeLayoutView, HomeMomentsView, HomeReleasesView,
    HomeShelfView, HomeUpNextItem, HomeUpNextView, HomeWaveRow, HomeWaveView,
};

const WAVE_ROWS: usize = 5;
const MOSAIC_COVERS: usize = 4;
const UP_NEXT_LIMIT: usize = 30;
const MOMENTS_LIMIT: usize = 5;
const ARCHIVE_LIKES_LIMIT: usize = 50;

pub fn build_wave_view(store: &Store, layout: &HomeLayoutView) -> HomeWaveView {
    let list = read_list(store, &ListKey::HomeWave);
    let home = read_slice::<HomeStateSnap>(store, sc_library::HOME_KEY);
    let (clusters, trouble) = list.clusters();
    let trouble = if list.error.is_some() && !list.fetching {
        Some(sc_library::WaveTrouble::Error)
    } else {
        trouble
    };
    let available: HashSet<ClusterId> = clusters.iter().map(|c| c.id).collect();
    let stations: Vec<ClusterId> = layout
        .all_stations
        .iter()
        .filter(|e| !e.hidden)
        .map(|e| e.id)
        .filter(|id| {
            *id == ClusterId::Wave
                || available.contains(id)
                || (list.loading && *id != ClusterId::Discover)
        })
        .collect();
    let active = if stations.contains(&home.active) {
        home.active
    } else if stations.contains(&home.station) {
        home.station
    } else {
        ClusterId::Wave
    };
    let wave_urns = wave_track_urns(&list, &clusters);
    HomeWaveView {
        stations,
        active,
        rows: station_rows(store, active, &wave_urns, &clusters),
        mosaic_urns: wave_urns.iter().take(MOSAIC_COVERS).cloned().collect(),
        can_play: !wave_urns.is_empty(),
        loading: list.loading,
        fetching: list.fetching,
        trouble,
    }
}

pub fn build_up_next_view(store: &Store) -> HomeUpNextView {
    let queue = read_slice::<QueueSnap>(store, sc_player::QUEUE_KEY);
    let start = queue.index.map_or(0, |index| {
        index.saturating_add(usize::from(!queue.detached))
    });
    let items = queue
        .tracks
        .iter()
        .enumerate()
        .skip(start)
        .take(UP_NEXT_LIMIT)
        .map(|(queue_index, urn)| {
            let tr = read_track(store, urn);
            HomeUpNextItem {
                urn: urn.clone(),
                queue_index,
                title: tr.title,
                artist: tr.artist,
                artist_route: tr.artist_route,
                cover_raw: tr.cover_raw,
                duration_ms: tr.duration_ms,
                rating: tr.rating,
                has_video: tr.has_video,
            }
        })
        .collect();
    HomeUpNextView { items }
}

pub fn build_shelf_view(store: &Store, layout: &HomeLayoutView) -> HomeShelfView {
    let settings = read_slice::<DesktopSettings>(store, scd_settings::SLICE_KEY);
    let tab = settings.home_shelf_tab;
    let open = settings.home_shelf_open;
    let releases = read_list(store, &ListKey::Releases);
    let heard_vec = releases.releases_heard();
    let heard_set: HashSet<&str> = heard_vec.iter().map(String::as_str).collect();
    let (unheard_releases, releases_count) = if layout.premium {
        let lib_list = crate::ui_library::layout::read_list(store, &ListKey::Releases);
        let (items, _, unheard) =
            crate::ui_library::releases::project_release_items(store, None, &lib_list, None);
        (unheard, items.len())
    } else {
        (0, 0)
    };
    if tab == HomeShelfTab::Releases && !layout.premium {
        return HomeShelfView {
            tab,
            open,
            locked: true,
            unheard_releases,
            releases_count,
            ..HomeShelfView::default()
        };
    }
    let list = read_list(store, &tab_list_key(tab));
    let items = shelf_items(store, tab, &list.items, &heard_set);
    HomeShelfView {
        tab,
        open,
        loading: list.loading,
        fetching: list.fetching,
        error: list.error.is_some() && items.is_empty(),
        more: list.more,
        locked: false,
        items,
        unheard_releases,
        releases_count,
    }
}

pub fn build_moments_view(store: &Store) -> HomeMomentsView {
    let list = read_list(store, &ListKey::MomentsTeaser);
    let urns = list
        .items
        .iter()
        .filter(|urn| track_has_avatar(store, urn))
        .take(MOMENTS_LIMIT)
        .cloned()
        .collect();
    HomeMomentsView {
        urns,
        loading: list.loading,
    }
}

pub fn build_releases_view(store: &Store, layout: &HomeLayoutView) -> HomeReleasesView {
    if !layout.premium {
        return HomeReleasesView {
            locked: true,
            ..HomeReleasesView::default()
        };
    }
    let list = read_list(store, &ListKey::Releases);
    let lib_list = crate::ui_library::layout::read_list(store, &ListKey::Releases);
    let (items, _, unheard) =
        crate::ui_library::releases::project_release_items(store, None, &lib_list, None);
    let heard = list.releases_heard();
    HomeReleasesView {
        error: list.error.is_some() && items.is_empty(),
        items,
        urns: list.items,
        heard,
        unheard,
        loading: list.loading,
        locked: false,
    }
}

pub fn build_archive_view(store: &Store) -> HomeArchiveView {
    HomeArchiveView {
        superlikes: archive_shelf(store, &ListKey::Superlikes, usize::MAX),
        likes: archive_shelf(store, &ListKey::Likes, ARCHIVE_LIKES_LIMIT),
        recommended: archive_shelf(store, &ListKey::DiscoverFeed, usize::MAX),
    }
}

fn archive_shelf(store: &Store, key: &ListKey, limit: usize) -> HomeArchiveShelf {
    let list = read_list(store, key);
    HomeArchiveShelf {
        error: list.error.is_some() && list.items.is_empty(),
        urns: list.items.into_iter().take(limit).collect(),
        loading: list.loading,
    }
}

fn wave_track_urns(list: &ListSnap, clusters: &[ClusterSnap]) -> Vec<String> {
    if !list.items.is_empty() {
        return list.items.clone();
    }
    clusters
        .iter()
        .find(|c| c.id == ClusterId::Wave)
        .map(|c| c.tracks.clone())
        .unwrap_or_default()
}

fn station_rows(
    store: &Store,
    active: ClusterId,
    wave_urns: &[String],
    clusters: &[ClusterSnap],
) -> Vec<HomeWaveRow> {
    if active == ClusterId::Wave {
        return wave_urns
            .iter()
            .take(WAVE_ROWS)
            .map(|urn| track_wave_row(store, urn))
            .collect();
    }
    let Some(cluster) = clusters.iter().find(|c| c.id == active) else {
        return Vec::new();
    };
    if !cluster.neighbors.is_empty() {
        return cluster
            .neighbors
            .iter()
            .map(|n| {
                let tr = read_track(store, &n.track_urn);
                HomeWaveRow {
                    urn: n.track_urn.clone(),
                    artist_id: Some(n.artist_id.clone()),
                    artist_route: Some(format!(
                        "/artist/{}",
                        crate::ui_search::encode_uri(&n.artist_id)
                    )),
                    title: if n.artist_name.is_empty() {
                        tr.artist
                    } else {
                        n.artist_name.clone()
                    },
                    subtitle: tr.title,
                    cover_raw: n.avatar_url.clone().or(tr.cover_raw),
                    duration_ms: tr.duration_ms,
                    rating: tr.rating,
                    has_video: tr.has_video,
                }
            })
            .collect();
    }
    cluster
        .tracks
        .iter()
        .map(|urn| track_wave_row(store, urn))
        .collect()
}

fn track_wave_row(store: &Store, urn: &str) -> HomeWaveRow {
    let tr = read_track(store, urn);
    HomeWaveRow {
        urn: urn.to_owned(),
        artist_id: None,
        artist_route: tr.artist_route,
        title: tr.title,
        subtitle: tr.artist,
        cover_raw: tr.cover_raw,
        duration_ms: tr.duration_ms,
        rating: tr.rating,
        has_video: tr.has_video,
    }
}

fn track_has_avatar(store: &Store, urn: &str) -> bool {
    store
        .get(&format!("track:{urn}"))
        .and_then(|s| {
            s.value
                .pointer("/user/avatar_url")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .map(str::to_owned)
        })
        .is_some_and(|s| !s.is_empty())
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;
