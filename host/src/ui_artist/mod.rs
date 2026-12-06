mod actions;
mod args;
mod build_hero;
mod build_tabs;
mod controller;
mod snap;
mod types;
mod watch;

use sc_app::{App, Builder, Change};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

pub use self::args::{
    ArtistHoverArgs, ArtistMountArgs, ArtistPlayTrackArgs, ArtistPlayWaveItemArgs, ArtistRetryArgs,
    ArtistRetryScope, ArtistSortArgs, ArtistTabArgs, ArtistViewArgs,
};
use self::controller::ArtistController;
pub use self::controller::ArtistSlices;
pub use self::types::{
    ArtistAlbumCardItem, ArtistAlbumsView, ArtistCoversView, ArtistHeroView, ArtistPlayView,
    ArtistRelatedItem, ArtistRelatedView, ArtistScAccountItem, ArtistSocialItem, ArtistTabId,
    ArtistTabItem, ArtistTabsView, ArtistTracksView, ArtistTracksViewMode, ArtistWaveView,
    ArtistYearAlbumsGroup, ArtistYearTracksGroup, UI_ARTIST_ALBUMS_KEY, UI_ARTIST_COVERS_KEY,
    UI_ARTIST_HERO_KEY, UI_ARTIST_PLAY_KEY, UI_ARTIST_RELATED_KEY, UI_ARTIST_TABS_KEY,
    UI_ARTIST_TRACKS_KEY, UI_ARTIST_WAVE_KEY,
};
use self::watch::{Dirty, classify};

pub fn register(app: &mut Builder) -> ArtistSlices {
    let slices = ArtistSlices {
        hero: app.slice(UI_ARTIST_HERO_KEY, ArtistHeroView::default()),
        play: app.slice(UI_ARTIST_PLAY_KEY, ArtistPlayView::default()),
        wave: app.slice(UI_ARTIST_WAVE_KEY, ArtistWaveView::default()),
        tabs: app.slice(UI_ARTIST_TABS_KEY, ArtistTabsView::default()),
        tracks: app.slice(UI_ARTIST_TRACKS_KEY, ArtistTracksView::default()),
        covers: app.slice(UI_ARTIST_COVERS_KEY, ArtistCoversView::default()),
        albums: app.slice(UI_ARTIST_ALBUMS_KEY, ArtistAlbumsView::default()),
        related: app.slice(UI_ARTIST_RELATED_KEY, ArtistRelatedView::default()),
    };
    app.provide(ArtistController::new());
    app.method("ui.artist_mount", actions::mount);
    app.method("ui.artist_retry", actions::retry);
    app.method("ui.artist_set_tab", actions::set_tab);
    app.method("ui.artist_set_tracks_sort", actions::set_tracks_sort);
    app.method("ui.artist_set_tracks_view", actions::set_tracks_view);
    app.method(
        "ui.artist_toggle_wave_collapsed",
        actions::toggle_wave_collapsed,
    );
    app.method("ui.artist_play_wave", actions::play_wave);
    app.method("ui.artist_play_wave_item", actions::play_wave_item);
    app.method("ui.artist_play_all", actions::play_all);
    app.method("ui.artist_play_track", actions::play_track);
    app.method("ui.artist_toggle_pin", actions::toggle_pin);
    app.method("ui.artist_toggle_block", actions::toggle_block);
    app.method("ui.artist_hover", actions::hover);
    slices
}

pub fn bind(app: &App, slices: ArtistSlices) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<ArtistController>().clone();
    controller.attach(slices);
    let mut bus = app.store().bus().subscribe();

    rt.spawn(async move {
        loop {
            let first = match bus.recv().await {
                Ok(Change::Slice(changed)) => Some(changed.key.to_string()),
                Ok(Change::Event(_)) => continue,
                Err(RecvError::Closed) => return,
                Err(RecvError::Lagged(_)) => None,
            };
            let mut all = first.is_none();
            let mut keys = Vec::new();
            if let Some(k) = first {
                keys.push(k);
            }
            while let Ok(msg) = bus.try_recv() {
                if let Change::Slice(changed) = msg {
                    keys.push(changed.key.to_string());
                }
            }
            if keys.len() > 256 {
                all = true;
            }
            let Some(id) = controller.current_id() else {
                continue;
            };
            let dirty = if all {
                Dirty::all()
            } else {
                classify(&keys, &id)
            };
            if dirty.any() {
                controller.sync(&app, dirty);
            }
        }
    })
    .abort_handle()
}
