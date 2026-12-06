mod actions;
mod args;
mod collection;
mod controller;
pub(crate) mod display;
pub(crate) mod hub;
pub(crate) mod layout;
mod play;
mod snap;
mod types;
mod watch;

use sc_app::{App, Builder, Change};
use sc_library::Library;
use sc_rpc::RpcError;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

pub use self::args::{
    LibraryFilterArgs, LibraryGenreArgs, LibraryMountArgs, LibraryMountMode, LibraryOrderSection,
    LibraryPlayAllArgs, LibraryPlayAllSource, LibraryPlayPlaylistArgs, LibraryPlaySource,
    LibraryPlayTrackArgs, LibraryRefreshArgs, LibraryRefreshScope, LibraryReorderArgs,
    LibraryResetOrderArgs, LibrarySectionArgs, LibraryStatsPeriodArgs, LibraryToggleBlockArgs,
};
use self::controller::LibraryController;
pub use self::controller::LibrarySlices;
use self::layout::build_layout_view;
pub use self::types::{
    LibraryCollectionView, LibraryFreshView, LibraryHistoryItem, LibraryHubBlock,
    LibraryHubBlockEntry, LibraryHubView, LibraryLayoutView, LibraryLocalItem, LibraryNoticeKind,
    LibraryPlaylistItem, LibrarySection, LibrarySoundprint, LibraryStatsTeaser, LibrarySyncNotice,
    LibraryTrackItem, LibraryUserItem, LibraryWaitRail, UI_LIBRARY_COLLECTION_KEY,
    UI_LIBRARY_HUB_KEY, UI_LIBRARY_LAYOUT_KEY,
};
use self::watch::{is_collection_key, is_hub_key, is_layout_key};

pub fn register(app: &mut Builder) -> LibrarySlices {
    let store = app.store().clone();
    let initial_layout = build_layout_view(&store);
    let slices = LibrarySlices {
        layout: app.slice(UI_LIBRARY_LAYOUT_KEY, initial_layout),
        hub: app.slice(UI_LIBRARY_HUB_KEY, LibraryHubView::default()),
        collection: app.slice(UI_LIBRARY_COLLECTION_KEY, LibraryCollectionView::default()),
    };
    app.provide(LibraryController::new());
    app.method("ui.library_mount", library_mount);
    app.method("ui.library_set_genre", library_set_genre);
    app.method("ui.library_set_filter", library_set_filter);
    app.method("ui.library_set_stats_period", library_set_stats_period);
    app.method("ui.library_play_sound", play::play_sound);
    app.method("ui.library_play_track", play::play_track);
    app.method("ui.library_play_all", play::play_all);
    app.method("ui.library_queue_fresh", play::queue_fresh);
    app.method("ui.library_queue_next", play::queue_next);
    app.method("ui.library_play_playlist", play::play_playlist);
    app.method("ui.library_more", actions::more_section);
    app.method("ui.library_refresh", actions::refresh);
    app.method("ui.library_toggle_block", actions::toggle_block);
    app.method("ui.library_reset_blocks", actions::reset_blocks);
    app.method("ui.library_toggle_quick_pin", actions::toggle_quick_pin);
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
    let mut last_layout = build_layout_view(&store);
    let mut bus = store.bus().subscribe();

    app.runtime()
        .spawn(async move {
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
                }
            }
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

async fn library_set_stats_period(app: App, args: LibraryStatsPeriodArgs) -> Result<(), RpcError> {
    let controller = app.state::<LibraryController>().clone();
    let library = app.state::<Library>().clone();
    controller.set_stats_period(args.period);
    controller.sync_opened(app.store(), &library);
    controller.push_collection(app.store(), &library);
    Ok(())
}
