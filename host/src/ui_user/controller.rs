use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Slice};
use sc_library::{Library, ListKey};
use tokio::task::AbortHandle;

use super::build_hero::{build_follow, build_hero, read_user_extra, read_user_profile};
use super::build_tabs::{
    active_list_key, build_connections, build_my_music, build_playlists, build_tabs, build_tracks,
};
use super::types::{
    UserConnectionsMode, UserConnectionsView, UserFollowView, UserHeroView, UserMyMusicView,
    UserPlaylistsView, UserTabId, UserTabsView, UserTracksView,
};
use super::watch::Dirty;
use crate::ui_collection::CollectionPlayView;
use crate::ui_collection::helpers::{build_play_view, set_if_changed};
use crate::ui_library::layout::{AuthSnap, read_list, read_slice};

pub struct UserSlices {
    pub(crate) hero: Slice<UserHeroView>,
    pub(crate) follow: Slice<UserFollowView>,
    pub(crate) play: Slice<CollectionPlayView>,
    pub(crate) my_music: Slice<UserMyMusicView>,
    pub(crate) tabs: Slice<UserTabsView>,
    pub(crate) tracks: Slice<UserTracksView>,
    pub(crate) playlists: Slice<UserPlaylistsView>,
    pub(crate) connections: Slice<UserConnectionsView>,
}

#[derive(Default)]
struct State {
    urn: Option<String>,
    tab: UserTabId,
    query: String,
    soundprint_genre: Option<String>,
    follow_busy: bool,
    opened: HashSet<ListKey>,
    checked: HashSet<String>,
    hover_task: Option<AbortHandle>,
}

#[derive(Clone)]
pub(crate) struct UserController {
    state: Arc<Mutex<State>>,
    slices: Arc<Mutex<Option<UserSlices>>>,
}

impl UserController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
            slices: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn attach(&self, slices: UserSlices) {
        *self.slices.lock().unwrap_or_else(PoisonError::into_inner) = Some(slices);
    }

    pub(crate) fn current_urn(&self) -> Option<String> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .urn
            .clone()
    }

    pub(crate) fn active_state(&self) -> (Option<String>, UserTabId, String, Option<String>, bool) {
        let g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        (
            g.urn.clone(),
            g.tab,
            g.query.clone(),
            g.soundprint_genre.clone(),
            g.follow_busy,
        )
    }

    pub(crate) fn set_mount(&self, urn: Option<String>) {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if g.urn == urn {
            return;
        }
        g.urn = urn;
        g.tab = UserTabId::Popular;
        g.query.clear();
        g.soundprint_genre = None;
        g.follow_busy = false;
        g.checked.clear();
        if let Some(t) = g.hover_task.take() {
            t.abort();
        }
    }

    pub(crate) fn set_tab(&self, tab: UserTabId) {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if g.tab != tab {
            g.tab = tab;
            g.query.clear();
        }
    }

    pub(crate) fn set_query(&self, query: String) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .query = query;
    }

    pub(crate) fn set_soundprint_genre(&self, genre: Option<String>) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .soundprint_genre = genre;
    }

    pub(crate) fn try_begin_follow(&self) -> bool {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if g.follow_busy {
            return false;
        }
        g.follow_busy = true;
        true
    }

    pub(crate) fn end_follow(&self) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .follow_busy = false;
    }

    pub(crate) fn set_hover_task(&self, task: Option<AbortHandle>) {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(prev) = g.hover_task.take() {
            prev.abort();
        }
        g.hover_task = task;
    }

    pub(crate) fn sync(&self, app: &App, dirty: Dirty) {
        let (urn, tab, query, genre, _) = self.active_state();
        let library = app.state::<Library>();
        let store = app.store();

        let Some(urn) = urn else {
            self.sync_opened(library, HashSet::new());
            self.clear_slices();
            return;
        };

        let auth = read_slice::<AuthSnap>(store, sc_auth::SLICE_KEY);
        let is_own = auth
            .user
            .as_ref()
            .is_some_and(|me| me.urn.as_str() == urn.as_str());
        let extra = read_user_extra(store, &urn);
        let has_star = if is_own {
            store
                .get(sc_pay::SUBSCRIPTION_KEY)
                .and_then(|s| s.value.get("premium").and_then(|v| v.as_bool()))
                .unwrap_or(false)
        } else {
            extra.premium.unwrap_or(false)
        };

        let mut desired = HashSet::from([
            ListKey::User { urn: urn.clone() },
            ListKey::UserExtra { urn: urn.clone() },
            ListKey::UserPopular { urn: urn.clone() },
            active_list_key(&urn, tab, &query),
        ]);
        if has_star {
            desired.insert(ListKey::UserAura { urn: urn.clone() });
        }
        if is_own {
            desired.insert(ListKey::Likes);
        }

        let should_check = !is_own
            && auth.logged_in
            && self
                .state
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .checked
                .insert(urn.clone());
        self.sync_opened(library, desired);
        if should_check {
            let lib = library.clone();
            let target = urn.clone();
            app.runtime().spawn(async move {
                lib.check(&target).await;
            });
        }

        let slices = self.slices.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(s) = slices.as_ref() else {
            return;
        };

        let user_list = read_list(store, &ListKey::User { urn: urn.clone() });
        let profile = read_user_profile(store, &urn);

        if dirty.hero {
            set_if_changed(&s.hero, build_hero(store, &urn, &user_list));
        }
        if dirty.follow {
            set_if_changed(&s.follow, build_follow(store, &urn, false));
        }
        if dirty.my_music {
            set_if_changed(&s.my_music, build_my_music(store, is_own, genre.as_deref()));
        }
        if dirty.tabs {
            set_if_changed(&s.tabs, build_tabs(profile.as_ref(), tab, &query));
        }
        if dirty.tracks
            && matches!(
                tab,
                UserTabId::Popular | UserTabId::Tracks | UserTabId::Likes
            )
        {
            set_if_changed(&s.tracks, build_tracks(store, &urn, tab, &query));
        }
        if dirty.playlists && tab == UserTabId::Playlists {
            set_if_changed(&s.playlists, build_playlists(store, &urn, &query));
        }
        if dirty.connections && matches!(tab, UserTabId::Followers | UserTabId::Following) {
            let mode = if tab == UserTabId::Followers {
                UserConnectionsMode::Followers
            } else {
                UserConnectionsMode::Following
            };
            set_if_changed(&s.connections, build_connections(store, &urn, mode));
        }
        if dirty.play {
            let play_key = if matches!(
                tab,
                UserTabId::Popular | UserTabId::Tracks | UserTabId::Likes
            ) {
                active_list_key(&urn, tab, &query)
            } else {
                ListKey::UserPopular { urn: urn.clone() }
            };
            let play_urns = read_list(store, &play_key).items;
            set_if_changed(&s.play, build_play_view(store, &play_urns));
        }
    }

    fn sync_opened(&self, library: &Library, desired: HashSet<ListKey>) {
        let (to_open, to_close) = {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let open: Vec<ListKey> = desired.difference(&g.opened).cloned().collect();
            let close: Vec<ListKey> = g.opened.difference(&desired).cloned().collect();
            g.opened = desired;
            (open, close)
        };
        for key in to_open {
            library.open(key);
        }
        for key in to_close {
            library.close(&key);
        }
    }

    fn clear_slices(&self) {
        let slices = self.slices.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(s) = slices.as_ref() else {
            return;
        };
        set_if_changed(&s.hero, UserHeroView::default());
        set_if_changed(&s.follow, UserFollowView::default());
        set_if_changed(&s.play, CollectionPlayView::default());
        set_if_changed(&s.my_music, UserMyMusicView::default());
        set_if_changed(&s.tabs, UserTabsView::default());
        set_if_changed(&s.tracks, UserTracksView::default());
        set_if_changed(&s.playlists, UserPlaylistsView::default());
        set_if_changed(&s.connections, UserConnectionsView::default());
    }
}
