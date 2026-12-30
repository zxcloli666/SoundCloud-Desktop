mod actions;
mod args;
mod build_hero;
mod build_tracks;
mod controller;
mod play;
mod save;
mod types;
mod watch;

use sc_app::{App, Builder};
use sc_cache::Cache;
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};

pub use self::args::{
    PlaylistArrangeArgs, PlaylistDropDupesArgs, PlaylistEditArgs, PlaylistExportArgs,
    PlaylistGenresArgs, PlaylistHoverArgs, PlaylistMountArgs, PlaylistMoveArgs,
    PlaylistPlayAllArgs, PlaylistPlayTrackArgs, PlaylistQueryArgs, PlaylistRemoveArgs,
    PlaylistRetryArgs, PlaylistRetryScope, PlaylistSharingArgs, PlaylistSortArgs, PlaylistUndoArgs,
    PlaylistUrnArgs,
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
    app.method("ui.playlist_set_genres", actions::set_genres);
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
    app.method("ui.playlist_save_cache", save::save_cache);
    app.method("ui.playlist_cancel_cache", save::cancel_cache);
    app.method("ui.playlist_export", save::export);
    app.method("ui.playlist_cancel_export", save::cancel_export);
    slices
}

pub(crate) fn sync_save(app: &App) {
    if !*app.watch_drawing().borrow() {
        return;
    }
    let controller = app.state::<PlaylistController>();
    if controller.current_urn().is_some() {
        controller.sync(
            app,
            Dirty {
                save: true,
                ..Default::default()
            },
        );
    }
}

pub fn bind(app: &App, slices: PlaylistSlices) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<PlaylistController>().clone();
    controller.attach(slices);
    let drawing = app.watch_drawing();

    rt.spawn(async move {
        let store = app.store().clone();
        run_projection(store, drawing, move |batch| {
            let (Some(urn), curator) = controller.mounted() else {
                return;
            };
            let dirty = match &batch {
                Batch::All => Dirty::all(),
                Batch::Keys(keys) => classify(keys, &urn, curator.as_deref()),
            };
            if dirty.forge && !controller.mp3_supported() {
                let bg_app = app.clone();
                let bg_ctrl = controller.clone();
                app.runtime().spawn(async move {
                    if bg_app.state::<Cache>().mp3_supported().await {
                        bg_ctrl.set_mp3(true);
                        sync_save(&bg_app);
                    }
                });
            }
            if dirty.any() {
                controller.sync(&app, dirty);
            }
        })
        .await;
    })
    .abort_handle()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use sc_app::{App, Config, PortError, Ports, Slice, Window};
    use scd_dialogs::{DialogsConfig, NativePicker};
    use scd_opener::{OpenerConfig, SystemOpener};
    use serde_json::{Value, json};

    use super::build_hero::build_hero;

    const URN: &str = "soundcloud:playlists:501";

    struct NoWindow;

    impl Window for NoWindow {
        fn minimize(&self) -> Result<(), PortError> {
            Ok(())
        }
        fn toggle_maximize(&self) -> Result<(), PortError> {
            Ok(())
        }
        fn close(&self) -> Result<(), PortError> {
            Ok(())
        }
        fn start_drag(&self) -> Result<(), PortError> {
            Ok(())
        }
        fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
            Ok(())
        }
        fn is_fullscreen(&self) -> Result<bool, PortError> {
            Ok(false)
        }
    }

    fn app_with_playlist(auth: Value) -> (App, Slice<Value>) {
        let config = Config {
            version: "0.0.0".to_owned(),
            data_dir: PathBuf::new(),
            cache_dir: PathBuf::new(),
        };
        let ports = Ports {
            window: Arc::new(NoWindow),
            opener: Arc::new(SystemOpener::new(OpenerConfig::new(Vec::new()))),
            picker: Arc::new(NativePicker::new(DialogsConfig::default())),
        };
        let mut builder = App::builder(config, tokio::runtime::Handle::current(), ports);
        let auth_slice = builder.slice(sc_auth::SLICE_KEY, auth);
        let playlists = builder.family("playlist:");
        playlists.set(
            URN,
            json!({
                "id": 501,
                "urn": URN,
                "title": "Night Drive",
                "user": { "id": 7, "urn": "soundcloud:users:7", "username": "loli" }
            }),
        );
        (builder.build(), auth_slice)
    }

    #[tokio::test]
    async fn hero_waits_for_signed_in_user_before_publishing_ownership() {
        let (app, auth) = app_with_playlist(json!({
            "logged_in": true,
            "validated": false,
            "user": null
        }));
        let pending = build_hero(app.store(), URN, &[]);
        assert!(!pending.loaded);
        assert!(pending.loading);
        assert!(!pending.is_owner);

        auth.set(json!({
            "logged_in": true,
            "validated": true,
            "user": { "urn": "soundcloud:users:7", "username": "loli" }
        }));
        let ready = build_hero(app.store(), URN, &[]);
        assert!(ready.loaded);
        assert!(ready.is_owner);
    }

    #[tokio::test]
    async fn hero_loads_immediately_when_logged_out_or_validated_without_user() {
        let (guest, _) = app_with_playlist(json!({
            "logged_in": false,
            "validated": false,
            "user": null
        }));
        let guest_hero = build_hero(guest.store(), URN, &[]);
        assert!(guest_hero.loaded);
        assert!(!guest_hero.is_owner);

        let (offline, _) = app_with_playlist(json!({
            "logged_in": true,
            "validated": true,
            "user": null
        }));
        let offline_hero = build_hero(offline.store(), URN, &[]);
        assert!(offline_hero.loaded);
        assert!(!offline_hero.is_owner);
    }
}
