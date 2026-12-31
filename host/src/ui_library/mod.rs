mod actions;
mod args;
mod collection;
mod controller;
pub(crate) mod display;
pub(crate) mod hub;
pub(crate) mod layout;
mod play;
pub(crate) mod releases;
mod snap;
mod types;
mod watch;

use sc_app::{App, Builder};
use sc_library::Library;
use sc_rpc::RpcError;
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};

pub use self::args::{
    LibraryExportLikesArgs, LibraryFilterArgs, LibraryGenreArgs, LibraryGenresArgs,
    LibraryMountArgs, LibraryMountMode, LibraryOrderSection, LibraryPlayAllArgs,
    LibraryPlayAllSource, LibraryPlayPlaylistArgs, LibraryPlaySource, LibraryPlayTrackArgs,
    LibraryRefreshArgs, LibraryRefreshScope, LibraryReleasesFilterArgs, LibraryReorderArgs,
    LibraryResetOrderArgs, LibrarySectionArgs, LibraryStatsPeriodArgs,
};
use self::controller::LibraryController;
pub use self::controller::LibrarySlices;
use self::layout::build_layout_view;
pub use self::releases::{LibraryReleaseItem, LibraryReleasesView, UI_LIBRARY_RELEASES_KEY};
pub use self::types::{
    GenreCountItem, LibraryCollectionView, LibraryFreshView, LibraryHistoryItem, LibraryHubBlock,
    LibraryHubView, LibraryLayoutView, LibraryLocalItem, LibraryNoticeKind, LibraryPlaylistItem,
    LibrarySection, LibrarySoundprint, LibraryStatsTeaser, LibrarySyncNotice, LibraryTrackItem,
    LibraryUserItem, LibraryWaitRail, UI_LIBRARY_COLLECTION_KEY, UI_LIBRARY_HUB_KEY,
    UI_LIBRARY_LAYOUT_KEY,
};
use self::watch::{is_collection_key, is_hub_key, is_layout_key, is_releases_key};

pub fn register(app: &mut Builder) -> LibrarySlices {
    let store = app.store().clone();
    let initial_layout = build_layout_view(&store);
    let slices = LibrarySlices {
        layout: app.slice(UI_LIBRARY_LAYOUT_KEY, initial_layout),
        hub: app.slice(UI_LIBRARY_HUB_KEY, LibraryHubView::default()),
        collection: app.slice(UI_LIBRARY_COLLECTION_KEY, LibraryCollectionView::default()),
        releases: app.slice(UI_LIBRARY_RELEASES_KEY, LibraryReleasesView::default()),
    };
    app.provide(LibraryController::new());
    app.method("ui.library_mount", library_mount);
    app.method("ui.library_set_genre", library_set_genre);
    app.method("ui.library_set_filter", library_set_filter);
    app.method("ui.library_set_genres", library_set_genres);
    app.method("ui.library_export_likes", actions::export_likes);
    app.method("ui.library_set_stats_period", library_set_stats_period);
    app.method(
        "ui.library_set_releases_filter",
        library_set_releases_filter,
    );
    app.method("ui.library_more_releases", actions::more_releases);
    app.method("ui.library_play_release_album", play::play_release_album);
    app.method("ui.library_play_sound", play::play_sound);
    app.method("ui.library_play_track", play::play_track);
    app.method("ui.library_play_all", play::play_all);
    app.method("ui.library_queue_fresh", play::queue_fresh);
    app.method("ui.library_queue_next", play::queue_next);
    app.method("ui.library_play_playlist", play::play_playlist);
    app.method("ui.library_more", actions::more_section);
    app.method("ui.library_refresh", actions::refresh);
    if app
        .state::<crate::capabilities::Capabilities>()
        .is_none_or(|caps| caps.desktop_layout)
    {
        app.method("ui.library_toggle_quick_pin", actions::toggle_quick_pin);
    }
    app.method("ui.library_reorder", actions::reorder);
    app.method("ui.library_reset_order", actions::reset_order);
    slices
}

pub fn bind(app: &App, slices: LibrarySlices) -> AbortHandle {
    let store = app.store().clone();
    let library = app.state::<Library>().clone();
    let controller = app.state::<LibraryController>().clone();
    let layout_slice = slices.layout.clone();
    controller.attach(slices);
    let mut last_layout = layout_slice.get();
    let drawing = app.watch_drawing();

    app.runtime()
        .spawn(async move {
            run_projection(store.clone(), drawing, move |batch| {
                let (all, keys) = match &batch {
                    Batch::All => (true, &[][..]),
                    Batch::Keys(list) => (false, list.as_slice()),
                };
                let layout_hit = all || keys.iter().any(|k| is_layout_key(k));
                if layout_hit {
                    let next = build_layout_view(&store);
                    if next != last_layout {
                        layout_slice.set(next.clone());
                        last_layout = next;
                    }
                    controller.sync_opened(&store, &library);
                }
                match controller.mode() {
                    LibraryMountMode::None => {}
                    LibraryMountMode::Hub => {
                        if all || layout_hit || keys.iter().any(|k| is_hub_key(k)) {
                            controller.push_hub(&store, &library);
                        }
                    }
                    LibraryMountMode::Collection => {
                        let sec = controller.section();
                        if all || layout_hit || keys.iter().any(|k| is_collection_key(sec, k)) {
                            controller.pump_filter_pages(&store, &library);
                            controller.push_collection(&store, &library);
                        }
                    }
                    LibraryMountMode::Releases => {
                        if all || layout_hit || keys.iter().any(|k| is_releases_key(k)) {
                            controller.push_releases(&store);
                        }
                    }
                }
            })
            .await;
        })
        .abort_handle()
}

async fn library_mount(app: App, args: LibraryMountArgs) -> Result<(), RpcError> {
    let controller = app.state::<LibraryController>().clone();
    let library = app.state::<Library>().clone();
    controller.set_mount(args.mode, args.section);
    controller.sync_opened(app.store(), &library);
    match args.mode {
        LibraryMountMode::Hub => controller.push_hub(app.store(), &library),
        LibraryMountMode::Collection => {
            controller.pump_filter_pages(app.store(), &library);
            controller.push_collection(app.store(), &library);
        }
        LibraryMountMode::Releases => controller.push_releases(app.store()),
        LibraryMountMode::None => {}
    }
    Ok(())
}

async fn library_set_genre(app: App, args: LibraryGenreArgs) -> Result<(), RpcError> {
    let controller = app.state::<LibraryController>().clone();
    let library = app.state::<Library>().clone();
    controller.set_genre(args.genre);
    controller.push_hub(app.store(), &library);
    Ok(())
}

async fn library_set_filter(app: App, args: LibraryFilterArgs) -> Result<(), RpcError> {
    let controller = app.state::<LibraryController>().clone();
    let library = app.state::<Library>().clone();
    controller.set_filter(args.query);
    controller.pump_filter_pages(app.store(), &library);
    controller.push_collection(app.store(), &library);
    Ok(())
}

async fn library_set_genres(app: App, args: LibraryGenresArgs) -> Result<(), RpcError> {
    let controller = app.state::<LibraryController>().clone();
    let library = app.state::<Library>().clone();
    controller.set_genres(args.genres);
    controller.pump_filter_pages(app.store(), &library);
    controller.push_collection(app.store(), &library);
    Ok(())
}

async fn library_set_stats_period(app: App, args: LibraryStatsPeriodArgs) -> Result<(), RpcError> {
    let controller = app.state::<LibraryController>().clone();
    let library = app.state::<Library>().clone();
    controller.set_stats_period(args.period);
    controller.sync_opened(app.store(), &library);
    controller.push_collection(app.store(), &library);
    Ok(())
}

async fn library_set_releases_filter(
    app: App,
    args: LibraryReleasesFilterArgs,
) -> Result<(), RpcError> {
    let controller = app.state::<LibraryController>().clone();
    controller.set_releases_filter(args.filter);
    controller.push_releases(app.store());
    Ok(())
}
