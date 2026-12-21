use std::collections::HashSet;

use sc_library::{AlbumSort, ArtistSort, DiscoverChartWindow, ListKey};
use tokio::task::AbortHandle;

use super::atlas_layout::{DEFAULT_BOX_H, DEFAULT_BOX_W};
use super::build_catalog::CatalogParams;
use super::effects::DiscoverSlices;
use super::types::{DiscoverAlbumKindFilter, DiscoverAlbumMode, DiscoverStationTab, DiscoverTab};

pub(crate) struct State {
    pub mounted: bool,
    pub active_genre: Option<String>,
    pub atlas_box: (f32, f32),
    pub vibe_query: Option<String>,
    pub active_station_tab: Option<DiscoverStationTab>,
    pub tab: DiscoverTab,
    pub query: String,
    pub applied_query: Option<String>,
    pub album_mode: DiscoverAlbumMode,
    pub album_kind: DiscoverAlbumKindFilter,
    pub album_sort: AlbumSort,
    pub artist_sort: ArtistSort,
    pub artist_tag: String,
    pub charts_window: DiscoverChartWindow,
    pub surprising: bool,
    pub opened: HashSet<ListKey>,
    pub query_task: Option<AbortHandle>,
    pub slices: Option<DiscoverSlices>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mounted: false,
            active_genre: None,
            atlas_box: (DEFAULT_BOX_W, DEFAULT_BOX_H),
            vibe_query: None,
            active_station_tab: None,
            tab: DiscoverTab::Albums,
            query: String::new(),
            applied_query: None,
            album_mode: DiscoverAlbumMode::Feed,
            album_kind: DiscoverAlbumKindFilter::All,
            album_sort: AlbumSort::Recent,
            artist_sort: ArtistSort::Popular,
            artist_tag: "all".into(),
            charts_window: DiscoverChartWindow::D7,
            surprising: false,
            opened: HashSet::new(),
            query_task: None,
            slices: None,
        }
    }
}

pub(crate) fn params_of(g: &State) -> CatalogParams<'_> {
    CatalogParams {
        tab: g.tab,
        query: &g.query,
        applied_query: g.applied_query.as_deref(),
        album_mode: g.album_mode,
        album_kind: g.album_kind,
        album_sort: g.album_sort,
        artist_sort: g.artist_sort,
        artist_tag: &g.artist_tag,
    }
}

pub(crate) fn set_eq<T: PartialEq>(slot: &mut T, next: T) -> bool {
    if *slot == next {
        return false;
    }
    *slot = next;
    true
}
