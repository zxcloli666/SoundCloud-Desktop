use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Slice};
use sc_library::{Library, ListKey};
use tokio::task::AbortHandle;

use super::build::{
    album_scope, build_cast, build_hero, build_tracks, partition_tracks, read_album,
};
use super::types::{AlbumCastView, AlbumHeroView, AlbumTracksView};
use crate::ui_collection::helpers::{build_like_view, build_play_view, set_if_changed};
use crate::ui_collection::save::build_save_view;
use crate::ui_collection::{CollectionLikeView, CollectionPlayView, CollectionSaveView};
use crate::ui_library::layout::read_list;

pub struct AlbumSlices {
    pub(crate) hero: Slice<AlbumHeroView>,
    pub(crate) like: Slice<CollectionLikeView>,
    pub(crate) play: Slice<CollectionPlayView>,
    pub(crate) cast: Slice<AlbumCastView>,
    pub(crate) tracks: Slice<AlbumTracksView>,
    pub(crate) save: Slice<CollectionSaveView>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AlbumDirty {
    pub play: bool,
    pub like: bool,
    pub main: bool,
    pub save: bool,
    pub forge: bool,
}

impl AlbumDirty {
    pub fn all() -> Self {
        Self {
            play: true,
            like: true,
            main: true,
            save: true,
            forge: false,
        }
    }

    pub fn any(self) -> bool {
        self.play || self.like || self.main || self.save
    }
}

#[derive(Default)]
struct State {
    id: Option<String>,
    primary_artist_id: Option<String>,
    sc_playlist_urn: Option<String>,
    opened: HashSet<ListKey>,
    checked: HashSet<String>,
    mp3_supported: bool,
    hover_task: Option<AbortHandle>,
}

#[derive(Clone)]
pub(crate) struct AlbumController {
    state: Arc<Mutex<State>>,
    slices: Arc<Mutex<Option<AlbumSlices>>>,
}

impl AlbumController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
            slices: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn attach(&self, slices: AlbumSlices) {
        *self.slices.lock().unwrap_or_else(PoisonError::into_inner) = Some(slices);
    }

    pub(crate) fn current_id(&self) -> Option<String> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .id
            .clone()
    }

    pub(crate) fn tracked(&self) -> (Option<String>, Option<String>, Option<String>) {
        let g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        (
            g.id.clone(),
            g.primary_artist_id.clone(),
            g.sc_playlist_urn.clone(),
        )
    }

    pub(crate) fn set_mount(&self, id: Option<String>) {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if g.id != id {
            g.id = id;
            g.primary_artist_id = None;
            g.sc_playlist_urn = None;
            g.checked.clear();
            if let Some(t) = g.hover_task.take() {
                t.abort();
            }
        }
    }

    pub(crate) fn set_mp3(&self, ok: bool) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .mp3_supported = ok;
    }

    pub(crate) fn mp3_supported(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .mp3_supported
    }

    pub(crate) fn set_hover_task(&self, task: Option<AbortHandle>) {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(prev) = g.hover_task.take() {
            prev.abort();
        }
        g.hover_task = task;
    }

    pub(crate) fn sync(&self, app: &App, dirty: AlbumDirty) {
        let id = self.current_id();
        let library = app.state::<Library>();
        let store = app.store();

        let Some(id) = id else {
            self.sync_opened(library, HashSet::new());
            return;
        };

        let list = read_list(store, &ListKey::Album { id: id.clone() });
        let album = read_album(&list);
        let artist_id = album
            .as_ref()
            .and_then(|a| a.primary_artist.as_ref().map(|p| p.id.clone()));
        let pl_urn = album
            .as_ref()
            .and_then(|a| a.sc_playlist_urn.clone())
            .filter(|s| !s.trim().is_empty());

        let mut desired = HashSet::new();
        desired.insert(ListKey::Album { id: id.clone() });
        if let Some(aid) = &artist_id {
            desired.insert(ListKey::ArtistStar { id: aid.clone() });
        }

        let check_urn = {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            g.primary_artist_id = artist_id;
            g.sc_playlist_urn = pl_urn.clone();
            pl_urn
                .as_ref()
                .and_then(|u| g.checked.insert(u.clone()).then(|| u.clone()))
        };
        self.sync_opened(library, desired);
        if let Some(u) = check_urn {
            let lib = library.clone();
            app.runtime().spawn(async move {
                lib.check(&u).await;
            });
        }

        let slices = self.slices.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(s) = slices.as_ref() else {
            return;
        };
        let mp3 = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .mp3_supported;

        let (available, wanted, duration) = partition_tracks(store, &list.items);
        let playable_urns: Vec<String> = available.iter().map(|t| t.urn.clone()).collect();

        if dirty.play {
            set_if_changed(&s.play, build_play_view(store, &playable_urns));
        }
        if dirty.like {
            set_if_changed(&s.like, build_like_view(store, pl_urn.as_deref(), false));
        }
        if dirty.main {
            let total = available.len() + wanted.len();
            set_if_changed(
                &s.hero,
                build_hero(
                    store,
                    &id,
                    &list,
                    album.as_ref(),
                    available.len(),
                    total,
                    duration,
                ),
            );
            set_if_changed(&s.cast, build_cast(album.as_ref()));
            set_if_changed(
                &s.tracks,
                build_tracks(&id, available.clone(), wanted, duration),
            );
        }
        if dirty.save {
            let durations: Vec<u64> = available.iter().map(|t| t.duration_ms).collect();
            let title = album.as_ref().map(|a| a.title.as_str()).unwrap_or_default();
            let export_scope = ListKey::Album { id: id.clone() }.id();
            set_if_changed(
                &s.save,
                build_save_view(
                    app,
                    &album_scope(&id),
                    &export_scope,
                    title,
                    &playable_urns,
                    playable_urns.len(),
                    &durations,
                    mp3,
                ),
            );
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
}
