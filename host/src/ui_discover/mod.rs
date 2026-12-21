mod actions;
pub(crate) mod args;
mod atlas_layout;
#[cfg(test)]
mod atlas_tests;
pub(crate) mod build;
mod build_atlas;
mod build_catalog;
mod build_charts;
mod build_featured;
mod build_territory;
mod controller;
mod effects;
mod state;
mod types;
mod types_catalog;
mod types_charts;
mod watch;

use sc_app::{App, Builder};
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};

pub use args::{
    DiscoverAlbumKindArgs, DiscoverAlbumModeArgs, DiscoverAlbumSortArgs, DiscoverArtistSortArgs,
    DiscoverArtistTagArgs, DiscoverAtlasBoxArgs, DiscoverChartsPlayArgs, DiscoverChartsWindowArgs,
    DiscoverGenreArgs, DiscoverIdArgs, DiscoverMountArgs, DiscoverPlayStationItemArgs,
    DiscoverPlayTerritoryArgs, DiscoverQueryArgs, DiscoverRetryArgs, DiscoverRetryScope,
    DiscoverStationTabArgs, DiscoverTabArgs,
};
pub use types::{
    DiscoverAlbumCard, DiscoverAlbumFeedView, DiscoverAlbumKindFilter, DiscoverAlbumMode,
    DiscoverAlbumShelf, DiscoverArtistCard, DiscoverAtlasNode, DiscoverAtlasView,
    DiscoverCatalogView, DiscoverChartItemView, DiscoverChartsView, DiscoverEnergyBand,
    DiscoverFeaturedItem, DiscoverFeaturedView, DiscoverSpotlightItem, DiscoverStationTab,
    DiscoverStationTrack, DiscoverStationsView, DiscoverTab, DiscoverTerritoryTrack,
    DiscoverTerritoryView, DiscoverYearBucket, UI_DISCOVER_ATLAS_KEY, UI_DISCOVER_CATALOG_KEY,
    UI_DISCOVER_CHARTS_KEY, UI_DISCOVER_FEATURED_KEY, UI_DISCOVER_STATIONS_KEY,
    UI_DISCOVER_TERRITORY_KEY,
};

use controller::DiscoverController;
pub(crate) use effects::DiscoverSlices;

pub(crate) fn register(app: &mut Builder) -> DiscoverSlices {
    let controller = DiscoverController::new();
    let slices = DiscoverSlices {
        atlas: app.slice(UI_DISCOVER_ATLAS_KEY, DiscoverAtlasView::default()),
        territory: app.slice(UI_DISCOVER_TERRITORY_KEY, DiscoverTerritoryView::default()),
        featured: app.slice(UI_DISCOVER_FEATURED_KEY, DiscoverFeaturedView::default()),
        stations: app.slice(UI_DISCOVER_STATIONS_KEY, DiscoverStationsView::default()),
        catalog: app.slice(UI_DISCOVER_CATALOG_KEY, DiscoverCatalogView::default()),
        charts: app.slice(UI_DISCOVER_CHARTS_KEY, DiscoverChartsView::default()),
    };
    actions::register(app, controller.clone());
    app.provide(controller);
    slices
}

pub(crate) fn bind(app: &App, slices: DiscoverSlices) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let ctrl = app.state::<DiscoverController>().clone();
    ctrl.attach(slices);
    let drawing = app.watch_drawing();

    rt.spawn(async move {
        let store = app.store().clone();
        run_projection(store, drawing, move |batch| {
            let dirty = match &batch {
                Batch::All => watch::Dirty::all(),
                Batch::Keys(keys) => {
                    let mut d = watch::Dirty::default();
                    for key in keys {
                        let next = watch::classify(key);
                        d.atlas |= next.atlas;
                        d.territory |= next.territory;
                        d.featured |= next.featured;
                        d.stations |= next.stations;
                        d.catalog |= next.catalog;
                        d.charts |= next.charts;
                    }
                    d
                }
            };
            if dirty.any() {
                ctrl.sync(&app, dirty);
            }
        })
        .await;
    })
    .abort_handle()
}
