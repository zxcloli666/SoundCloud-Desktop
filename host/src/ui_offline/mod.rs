mod actions;
mod args;
mod build;
mod controller;
mod play;
mod publish;
mod sort;
mod sync;
mod types;

use sc_app::{App, Builder};
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};

pub use self::args::{
    OfflineClearArgs, OfflineExportCachedArgs, OfflineFilterArgs, OfflineLimitArgs,
    OfflineMountArgs, OfflinePlayArgs, OfflineQueryArgs, OfflineReorderArgs, OfflineScopeArgs,
    OfflineSectionArgs, OfflineSortArgs, OfflineUrnArgs,
};
pub use self::controller::OfflineSlices;
pub use self::types::{
    OFFLINE_TRACK_FAMILY, OfflineCollectionItem, OfflineCollectionsView, OfflineFilterMode,
    OfflineForgeView, OfflineHeadView, OfflineSection, OfflineSortMode, OfflineStorageView,
    OfflineToolbarView, OfflineTrackItem, OfflineTrackListView, UI_OFFLINE_COLLECTIONS_KEY,
    UI_OFFLINE_FORGE_KEY, UI_OFFLINE_HEAD_KEY, UI_OFFLINE_LIST_KEY, UI_OFFLINE_STORAGE_KEY,
    UI_OFFLINE_TOOLBAR_KEY,
};

use self::controller::OfflineController;

pub fn register(app: &mut Builder) -> OfflineSlices {
    let slices = OfflineSlices {
        head: app.slice(UI_OFFLINE_HEAD_KEY, OfflineHeadView::default()),
        forge: app.slice(UI_OFFLINE_FORGE_KEY, OfflineForgeView::default()),
        storage: app.slice(UI_OFFLINE_STORAGE_KEY, OfflineStorageView::default()),
        toolbar: app.slice(UI_OFFLINE_TOOLBAR_KEY, OfflineToolbarView::default()),
        collections: app.slice(
            UI_OFFLINE_COLLECTIONS_KEY,
            OfflineCollectionsView::default(),
        ),
        list: app.slice(UI_OFFLINE_LIST_KEY, OfflineTrackListView::default()),
        tracks: app.family(OFFLINE_TRACK_FAMILY),
    };
    app.provide(OfflineController::new());
    app.method("ui.offline_mount", actions::mount);
    app.method("ui.offline_refresh", actions::refresh);
    app.method("ui.offline_set_section", actions::set_section);
    app.method("ui.offline_open_collection", actions::open_collection);
    app.method("ui.offline_remove_collection", actions::remove_collection);
    app.method("ui.offline_set_query", actions::set_query);
    app.method("ui.offline_set_sort", actions::set_sort);
    app.method("ui.offline_set_filter", actions::set_filter);
    app.method("ui.offline_play", play::play);
    app.method("ui.offline_download_track", play::download_track);
    app.method("ui.offline_toggle_track", play::toggle_track);
    app.method("ui.offline_refetch_track", play::refetch_track);
    app.method("ui.offline_remove_track", play::remove_track);
    app.method("ui.offline_reorder", play::reorder);
    app.method("ui.offline_start_cache_likes", play::start_cache_likes);
    app.method("ui.offline_clear_cache", play::clear_cache);
    app.method("ui.offline_set_limit", play::set_limit);
    app.method("ui.offline_try_online", play::try_online);
    app.method("ui.offline_export_cached", play::export_cached);
    slices
}

pub fn bind(app: &App, slices: OfflineSlices) -> AbortHandle {
    let app = app.clone();
    let store = app.store().clone();
    let rt = app.runtime().clone();
    let drawing = app.watch_drawing();
    let controller = app.state::<OfflineController>().clone();
    controller.attach(slices);

    rt.spawn(async move {
        run_projection(store, drawing, move |batch| {
            if !controller.is_mounted() {
                return;
            }
            match batch {
                Batch::All => controller.request_refresh(&app),
                Batch::Keys(keys) => {
                    if keys.iter().any(|k| {
                        k == sc_cache::FORGE_KEY
                            || k == sc_cache::SAVED_KEY
                            || k == sc_cache::OFFLINE_KEY
                    }) {
                        controller.request_refresh(&app);
                    } else if keys.iter().any(|k| {
                        k == sc_settings::SLICE_KEY
                            || k == sc_local::LIBRARY_KEY
                            || k == sc_local::VIEW_KEY
                    }) {
                        controller.publish_view_if_mounted(&app);
                    }
                }
            }
        })
        .await;
    })
    .abort_handle()
}
