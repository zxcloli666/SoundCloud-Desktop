use std::collections::HashSet;

use sc_app::{App, Slice};
use sc_library::{DiscoverChartWindow, Library, ListKey};

use super::build::build_stations;
use super::build_atlas::build_atlas;
use super::build_catalog::{CatalogParams, build_catalog};
use super::build_charts::build_charts;
use super::build_featured::build_featured;
use super::build_territory::build_territory;
use super::types::{
    DiscoverAtlasView, DiscoverCatalogView, DiscoverChartsView, DiscoverFeaturedView,
    DiscoverStationTab, DiscoverStationsView, DiscoverTerritoryView,
};
use super::watch::Dirty;
use crate::ui_collection::helpers::set_if_changed;

pub(crate) struct DiscoverSlices {
    pub atlas: Slice<DiscoverAtlasView>,
    pub territory: Slice<DiscoverTerritoryView>,
    pub featured: Slice<DiscoverFeaturedView>,
    pub stations: Slice<DiscoverStationsView>,
    pub catalog: Slice<DiscoverCatalogView>,
    pub charts: Slice<DiscoverChartsView>,
}

pub(crate) struct SyncSnap<'a> {
    pub surprising: bool,
    pub active_genre: Option<&'a str>,
    pub atlas_box: (f32, f32),
    pub active_station_tab: Option<DiscoverStationTab>,
    pub catalog: CatalogParams<'a>,
    pub charts_window: DiscoverChartWindow,
}

pub(crate) fn push_slices(
    s: &DiscoverSlices,
    app: &App,
    dirty: Dirty,
    snap: &SyncSnap<'_>,
) -> Option<String> {
    let store = app.store();
    let mut vibe_needed: Option<String> = None;
    let atlas_view = if dirty.atlas || dirty.territory {
        let view = build_atlas(store, snap.surprising, snap.active_genre, snap.atlas_box);
        if let Some(node) = view
            .active_genre
            .as_deref()
            .and_then(|k| view.nodes.iter().find(|n| n.key == k))
            .filter(|n| !n.in_taste)
        {
            vibe_needed = Some(node.query.clone());
        }
        Some(view)
    } else {
        None
    };

    if !app.drawing() {
        return None;
    }
    if dirty.atlas
        && let Some(view) = &atlas_view
    {
        set_if_changed(&s.atlas, view.clone());
    }
    if dirty.territory
        && let Some(view) = &atlas_view
    {
        set_if_changed(&s.territory, build_territory(store, view));
    }
    if dirty.featured {
        set_if_changed(&s.featured, build_featured(store));
    }
    if dirty.stations {
        set_if_changed(&s.stations, build_stations(store, snap.active_station_tab));
    }
    if dirty.catalog {
        set_if_changed(&s.catalog, build_catalog(store, &snap.catalog));
    }
    if dirty.charts {
        set_if_changed(&s.charts, build_charts(store, snap.charts_window));
    }
    vibe_needed
}

pub(crate) fn diff_lists(
    opened: &mut HashSet<ListKey>,
    desired: HashSet<ListKey>,
) -> (Vec<ListKey>, Vec<ListKey>) {
    let to_close: Vec<ListKey> = opened.difference(&desired).cloned().collect();
    let to_open: Vec<ListKey> = desired.difference(opened).cloned().collect();
    *opened = desired;
    (to_open, to_close)
}

pub(crate) fn apply_lists(app: &App, to_open: Vec<ListKey>, to_close: Vec<ListKey>) {
    let library = app.state::<Library>();
    for key in to_close {
        library.close(&key);
    }
    for key in to_open {
        library.open(key);
    }
}
