mod actions;
mod args;
mod build_hero;
mod build_tabs;
mod controller;
mod types;
mod watch;

use sc_app::{App, Builder};
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};

pub use self::args::{
    UserAuraArgs, UserGenreArgs, UserHoverArgs, UserMountArgs, UserPlayPlaylistArgs,
    UserPlayTrackArgs, UserQueryArgs, UserRetryArgs, UserRetryScope, UserTabArgs,
};
use self::controller::UserController;
pub use self::controller::UserSlices;
pub use self::types::{
    UI_USER_CONNECTIONS_KEY, UI_USER_FOLLOW_KEY, UI_USER_HERO_KEY, UI_USER_MY_MUSIC_KEY,
    UI_USER_PLAY_KEY, UI_USER_PLAYLISTS_KEY, UI_USER_TABS_KEY, UI_USER_TRACKS_KEY,
    UserConnectionsMode, UserConnectionsView, UserErrorKind, UserFollowView, UserHeroView,
    UserMyMusicView, UserPlaylistsView, UserTabId, UserTabItem, UserTabsView, UserTracksView,
    UserWebProfileItem,
};
use self::watch::{Dirty, classify};
use crate::ui_collection::CollectionPlayView;
use crate::ui_library::layout::{AuthSnap, read_slice};

pub fn register(app: &mut Builder) -> UserSlices {
    let slices = UserSlices {
        hero: app.slice(UI_USER_HERO_KEY, UserHeroView::default()),
        follow: app.slice(UI_USER_FOLLOW_KEY, UserFollowView::default()),
        play: app.slice(UI_USER_PLAY_KEY, CollectionPlayView::default()),
        my_music: app.slice(UI_USER_MY_MUSIC_KEY, UserMyMusicView::default()),
        tabs: app.slice(UI_USER_TABS_KEY, UserTabsView::default()),
        tracks: app.slice(UI_USER_TRACKS_KEY, UserTracksView::default()),
        playlists: app.slice(UI_USER_PLAYLISTS_KEY, UserPlaylistsView::default()),
        connections: app.slice(UI_USER_CONNECTIONS_KEY, UserConnectionsView::default()),
    };
    app.provide(UserController::new());
    app.method("ui.user_mount", actions::mount);
    app.method("ui.user_retry", actions::retry);
    app.method("ui.user_set_tab", actions::set_tab);
    app.method("ui.user_set_query", actions::set_query);
    app.method("ui.user_more", actions::more);
    app.method("ui.user_toggle_follow", actions::toggle_follow);
    app.method("ui.user_toggle_pin", actions::toggle_pin);
    app.method("ui.user_toggle_block", actions::toggle_block);
    app.method("ui.user_set_aura", actions::set_aura);
    app.method(
        "ui.user_set_soundprint_genre",
        actions::set_soundprint_genre,
    );
    app.method("ui.user_play_all", actions::play_all);
    app.method("ui.user_play_track", actions::play_track);
    app.method("ui.user_play_playlist", actions::play_playlist);
    app.method("ui.user_hover", actions::hover);
    slices
}

pub fn bind(app: &App, slices: UserSlices) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<UserController>().clone();
    controller.attach(slices);
    let drawing = app.watch_drawing();

    rt.spawn(async move {
        let store = app.store().clone();
        run_projection(store, drawing, move |batch| {
            let (Some(urn), tab, _, _, _) = controller.active_state() else {
                return;
            };
            let is_own = read_slice::<AuthSnap>(app.store(), sc_auth::SLICE_KEY)
                .user
                .is_some_and(|me| me.urn == urn);
            let dirty = match &batch {
                Batch::All => Dirty::all(),
                Batch::Keys(keys) => classify(keys, &urn, tab, is_own),
            };
            if dirty.any() {
                controller.sync(&app, dirty);
            }
        })
        .await;
    })
    .abort_handle()
}
