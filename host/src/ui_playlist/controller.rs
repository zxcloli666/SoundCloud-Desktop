use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Slice};
use sc_library::{Library, ListKey};
use serde_json::Value;
use tokio::task::AbortHandle;

use super::build_hero::{
    build_curator, build_hero, build_ledger, build_more, declared_count, playlist_scope,
    read_playlist,
};
use super::build_tracks::{build_ribbon, build_tracks, raw_track_urns, visible_track_urns};
use super::types::{
    PlaylistCuratorView, PlaylistHeroView, PlaylistLedgerView, PlaylistMoreView,
    PlaylistRibbonView, PlaylistTracksView,
};
use super::watch::Dirty;
use crate::ui_collection::helpers::{build_like_view, build_play_view, set_if_changed};
use crate::ui_collection::save::build_save_view;
use crate::ui_collection::{CollectionLikeView, CollectionPlayView, CollectionSaveView};
use crate::ui_library::layout::read_list;

pub struct PlaylistSlices {
    pub(crate) hero: Slice<PlaylistHeroView>,
    pub(crate) like: Slice<CollectionLikeView>,
    pub(crate) play: Slice<CollectionPlayView>,
    pub(crate) curator: Slice<PlaylistCuratorView>,
    pub(crate) ledger: Slice<PlaylistLedgerView>,
    pub(crate) ribbon: Slice<PlaylistRibbonView>,
    pub(crate) tracks: Slice<PlaylistTracksView>,
    pub(crate) more: Slice<PlaylistMoreView>,
    pub(crate) save: Slice<CollectionSaveView>,
}

#[derive(Default)]
struct State {
    urn: Option<String>,
    curator_urn: Option<String>,
    query: String,
    opened: HashSet<ListKey>,
    checked: HashSet<String>,
    mp3_supported: bool,
    hover_task: Option<AbortHandle>,
}

#[derive(Clone)]
pub(crate) struct PlaylistController {
    state: Arc<Mutex<State>>,
    slices: Arc<Mutex<Option<PlaylistSlices>>>,
}

impl PlaylistController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
            slices: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn attach(&self, slices: PlaylistSlices) {
        *self.slices.lock().unwrap_or_else(PoisonError::into_inner) = Some(slices);
    }

    pub(crate) fn mounted(&self) -> (Option<String>, Option<String>) {
        let g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        (g.urn.clone(), g.curator_urn.clone())
    }

    pub(crate) fn current_urn(&self) -> Option<String> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .urn
            .clone()
    }

    pub(crate) fn query(&self) -> String {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .query
            .clone()
    }

    pub(crate) fn set_mount(&self, urn: Option<String>) {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if g.urn != urn {
            g.urn = urn;
            g.curator_urn = None;
            g.query.clear();
            g.checked.clear();
            if let Some(t) = g.hover_task.take() {
                t.abort();
            }
        }
    }

    pub(crate) fn set_query(&self, query: String) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .query = query;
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

    pub(crate) fn sync(&self, app: &App, dirty: Dirty) {
        let urn = self.current_urn();
        let library = app.state::<Library>();
        let store = app.store();

        let Some(urn) = urn else {
            self.sync_opened(library, HashSet::new());
            return;
        };

        let playlist = read_playlist(store, &urn);
        let curator_urn = playlist.as_ref().map(|p| p.user.urn.clone());
        let mut desired = HashSet::new();
        desired.insert(ListKey::Playlist { urn: urn.clone() });
        desired.insert(ListKey::PlaylistTracks { urn: urn.clone() });
        if let Some(c_urn) = &curator_urn {
            desired.insert(ListKey::User { urn: c_urn.clone() });
            desired.insert(ListKey::UserPlaylists { urn: c_urn.clone() });
        }

        let to_check = {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            g.curator_urn = curator_urn.clone();
            let mut check = Vec::new();
            if g.checked.insert(urn.clone()) {
                check.push(urn.clone());
            }
            if let Some(c_urn) = &curator_urn
                && g.checked.insert(c_urn.clone())
            {
                check.push(c_urn.clone());
            }
            check
        };
        self.sync_opened(library, desired);
        for check_urn in to_check {
            let lib = library.clone();
            app.runtime().spawn(async move {
                lib.check(&check_urn).await;
            });
        }

        self.push_dirty(app, &urn, dirty);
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

    fn push_dirty(&self, app: &App, urn: &str, dirty: Dirty) {
        let slices = self.slices.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(s) = slices.as_ref() else {
            return;
        };
        let store = app.store();
        let library = app.state::<Library>();
        let (query, mp3) = {
            let g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            (g.query.clone(), g.mp3_supported)
        };

        let need_raw = dirty.hero || dirty.tracks || dirty.play || dirty.save;
        let playlist = need_raw.then(|| read_playlist(store, urn)).flatten();
        let tr_list = need_raw.then(|| {
            read_list(
                store,
                &ListKey::PlaylistTracks {
                    urn: urn.to_owned(),
                },
            )
        });
        let raw = if let Some(list) = tr_list.as_ref() {
            raw_track_urns(playlist.as_ref(), list)
        } else {
            Vec::new()
        };
        let visible = if dirty.tracks || dirty.play {
            visible_track_urns(library, urn, &query, &raw)
        } else {
            Vec::new()
        };

        let next_play = dirty.play.then(|| build_play_view(store, &visible));
        let next_like = dirty.like.then(|| build_like_view(store, Some(urn), true));
        let next_hero = dirty.hero.then(|| build_hero(store, urn, &raw));
        let next_ledger = dirty.hero.then(|| build_ledger(store, urn, &raw));
        let next_curator = dirty.curator.then(|| build_curator(store, urn));
        let next_tracks = dirty
            .tracks
            .then(|| build_tracks(store, urn, &query, &raw, &visible));
        let next_ribbon = (dirty.tracks || dirty.play).then(|| {
            let play = next_play
                .clone()
                .unwrap_or_else(|| build_play_view(store, &visible));
            build_ribbon(store, urn, &visible, &play)
        });
        let next_more = dirty.more.then(|| build_more(store, urn));
        let next_save = dirty.save.then(|| {
            let durations: Vec<u64> = raw
                .iter()
                .filter_map(|u| {
                    store
                        .get(&format!("track:{u}"))
                        .and_then(|sl| sl.value.get("duration").and_then(Value::as_u64))
                })
                .collect();
            let title = playlist
                .as_ref()
                .map(|p| p.title.as_str())
                .unwrap_or_default();
            let total = playlist
                .as_ref()
                .zip(tr_list.as_ref())
                .map(|(p, l)| declared_count(p, l, raw.len()) as usize)
                .unwrap_or(raw.len());
            let export_scope = ListKey::PlaylistTracks {
                urn: urn.to_owned(),
            }
            .id();
            build_save_view(
                app,
                &playlist_scope(urn),
                &export_scope,
                title,
                &raw,
                total,
                &durations,
                mp3,
            )
        });

        if let Some(v) = next_play {
            set_if_changed(&s.play, v);
        }
        if let Some(v) = next_like {
            set_if_changed(&s.like, v);
        }
        if let Some(v) = next_hero {
            set_if_changed(&s.hero, v);
        }
        if let Some(v) = next_ledger {
            set_if_changed(&s.ledger, v);
        }
        if let Some(v) = next_curator {
            set_if_changed(&s.curator, v);
        }
        if let Some(v) = next_tracks {
            set_if_changed(&s.tracks, v);
        }
        if let Some(v) = next_ribbon {
            set_if_changed(&s.ribbon, v);
        }
        if let Some(v) = next_more {
            set_if_changed(&s.more, v);
        }
        if let Some(v) = next_save {
            set_if_changed(&s.save, v);
        }
    }
}
