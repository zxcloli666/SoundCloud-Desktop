mod actions;
mod args;
mod build_hero;
mod build_tracks;
mod controller;
mod play;
mod types;
mod watch;

use sc_app::{App, Builder, Change};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

pub use self::args::{
    PlaylistArrangeArgs, PlaylistDropDupesArgs, PlaylistEditArgs, PlaylistExportArgs,
    PlaylistHoverArgs, PlaylistMountArgs, PlaylistMoveArgs, PlaylistPlayAllArgs,
    PlaylistPlayTrackArgs, PlaylistQueryArgs, PlaylistRemoveArgs, PlaylistRetryArgs,
    PlaylistRetryScope, PlaylistSharingArgs, PlaylistSortArgs, PlaylistUrnArgs,
};
use self::controller::PlaylistController;
pub use self::controller::PlaylistSlices;
pub use self::types::{
    PlaylistCuratorView, PlaylistDuplicateGroup, PlaylistDuplicateItem, PlaylistHeroView,
    PlaylistLedgerView, PlaylistMoreView, PlaylistNoticeKind, PlaylistNoticeView,
    PlaylistRibbonView, PlaylistTracksView, RibbonBar, UI_PLAYLIST_CURATOR_KEY,
    UI_PLAYLIST_HERO_KEY, UI_PLAYLIST_LEDGER_KEY, UI_PLAYLIST_LIKE_KEY, UI_PLAYLIST_MORE_KEY,
    UI_PLAYLIST_PLAY_KEY, UI_PLAYLIST_RIBBON_KEY, UI_PLAYLIST_SAVE_KEY, UI_PLAYLIST_TRACKS_KEY,
};
use self::watch::{Dirty, classify};
use crate::ui_collection::{CollectionLikeView, CollectionPlayView, CollectionSaveView};

pub fn register(app: &mut Builder) -> PlaylistSlices {
    let slices = PlaylistSlices {
        hero: app.slice(UI_PLAYLIST_HERO_KEY, PlaylistHeroView::default()),
        like: app.slice(UI_PLAYLIST_LIKE_KEY, CollectionLikeView::default()),
        play: app.slice(UI_PLAYLIST_PLAY_KEY, CollectionPlayView::default()),
        curator: app.slice(UI_PLAYLIST_CURATOR_KEY, PlaylistCuratorView::default()),
        ledger: app.slice(UI_PLAYLIST_LEDGER_KEY, PlaylistLedgerView::default()),
        ribbon: app.slice(UI_PLAYLIST_RIBBON_KEY, PlaylistRibbonView::default()),
        tracks: app.slice(UI_PLAYLIST_TRACKS_KEY, PlaylistTracksView::default()),
        more: app.slice(UI_PLAYLIST_MORE_KEY, PlaylistMoreView::default()),
        save: app.slice(UI_PLAYLIST_SAVE_KEY, CollectionSaveView::default()),
    };
    app.provide(PlaylistController::new());
    app.method("ui.playlist_mount", actions::mount);
    app.method("ui.playlist_set_query", actions::set_query);
    app.method("ui.playlist_set_sort", actions::set_sort);
    app.method("ui.playlist_save_sort", actions::save_sort);
    app.method("ui.playlist_more", actions::more);
    app.method("ui.playlist_retry", actions::retry);
    app.method("ui.playlist_play_all", play::play_all);
    app.method("ui.playlist_play_track", play::play_track);
    app.method("ui.playlist_hover", play::hover);
    app.method("ui.playlist_play_related", play::play_related);
    app.method("ui.playlist_move_track", actions::move_track);
    app.method("ui.playlist_remove_track", actions::remove_track);
    app.method("ui.playlist_arrange", actions::arrange);
    app.method("ui.playlist_duplicates", actions::duplicates);
    app.method("ui.playlist_drop_duplicates", actions::drop_duplicates);
    app.method("ui.playlist_undo_order", actions::undo_order);
    app.method("ui.playlist_edit", actions::edit);
    app.method("ui.playlist_set_sharing", actions::set_sharing);
    app.method("ui.playlist_delete", actions::delete);
    app.method("ui.playlist_toggle_like", actions::toggle_like);
    app.method("ui.playlist_toggle_pin", actions::toggle_pin);
    app.method("ui.playlist_toggle_follow", actions::toggle_follow);
    app.method("ui.playlist_save_cache", actions::save_cache);
    app.method("ui.playlist_cancel_cache", actions::cancel_cache);
    app.method("ui.playlist_export", actions::export);
    app.method("ui.playlist_cancel_export", actions::cancel_export);
    slices
}

pub fn bind(app: &App, slices: PlaylistSlices) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<PlaylistController>().clone();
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
            let (Some(urn), curator) = controller.mounted() else {
                continue;
            };
            let dirty = if all {
                Dirty::all()
            } else {
                classify(&keys, &urn, curator.as_deref())
            };
            if dirty.any() {
                controller.sync(&app, dirty);
            }
        }
    })
    .abort_handle()
}
