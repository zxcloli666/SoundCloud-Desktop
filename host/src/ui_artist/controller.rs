use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Slice};
use sc_library::{ArtistRole, Library, ListKey, TracksSort};
use tokio::task::AbortHandle;

use super::build_hero::{build_hero, read_artist};
use super::build_tabs::{
    build_albums, build_covers, build_related, build_tabs, build_tracks, build_wave_and_play,
};
use super::types::{
    ArtistAlbumsView, ArtistCoversView, ArtistHeroView, ArtistPlayView, ArtistRelatedView,
    ArtistTabId, ArtistTabsView, ArtistTracksView, ArtistTracksViewMode, ArtistWaveView,
};
use super::watch::Dirty;
use crate::ui_collection::helpers::set_if_changed;
use crate::ui_library::layout::read_list;

pub struct ArtistSlices {
    pub(crate) hero: Slice<ArtistHeroView>,
    pub(crate) play: Slice<ArtistPlayView>,
    pub(crate) wave: Slice<ArtistWaveView>,
    pub(crate) tabs: Slice<ArtistTabsView>,
    pub(crate) tracks: Slice<ArtistTracksView>,
    pub(crate) covers: Slice<ArtistCoversView>,
    pub(crate) albums: Slice<ArtistAlbumsView>,
    pub(crate) related: Slice<ArtistRelatedView>,
}

struct State {
    id: Option<String>,
    tab: ArtistTabId,
    primary_sort: TracksSort,
    featured_sort: TracksSort,
    primary_view: ArtistTracksViewMode,
    featured_view: ArtistTracksViewMode,
    opened: HashSet<ListKey>,
    hover_task: Option<AbortHandle>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            id: None,
            tab: ArtistTabId::Tracks,
            primary_sort: TracksSort::Popular,
            featured_sort: TracksSort::Popular,
            primary_view: ArtistTracksViewMode::List,
            featured_view: ArtistTracksViewMode::List,
            opened: HashSet::new(),
            hover_task: None,
        }
    }
}

#[derive(Clone)]
pub(crate) struct ArtistController {
    state: Arc<Mutex<State>>,
    slices: Arc<Mutex<Option<ArtistSlices>>>,
}

impl ArtistController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
            slices: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn attach(&self, slices: ArtistSlices) {
        *self.slices.lock().unwrap_or_else(PoisonError::into_inner) = Some(slices);
    }

    pub(crate) fn current_id(&self) -> Option<String> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .id
            .clone()
    }

    pub(crate) fn active_state(
        &self,
    ) -> (
        Option<String>,
        ArtistTabId,
        ArtistRole,
        TracksSort,
        ArtistTracksViewMode,
    ) {
        let g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let role = if g.tab == ArtistTabId::Appears {
            ArtistRole::Featured
        } else {
            ArtistRole::Primary
        };
        let (sort, view) = match role {
            ArtistRole::Primary => (g.primary_sort, g.primary_view),
            ArtistRole::Featured => (g.featured_sort, g.featured_view),
        };
        (g.id.clone(), g.tab, role, sort, view)
    }

    pub(crate) fn set_mount(&self, id: Option<String>) {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if g.id == id {
            return;
        }
        g.id = id;
        g.tab = ArtistTabId::Tracks;
        g.primary_sort = TracksSort::Popular;
        g.featured_sort = TracksSort::Popular;
        g.primary_view = ArtistTracksViewMode::List;
        g.featured_view = ArtistTracksViewMode::List;
        if let Some(t) = g.hover_task.take() {
            t.abort();
        }
    }

    pub(crate) fn set_tab(&self, tab: ArtistTabId) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .tab = tab;
    }

    pub(crate) fn set_sort(&self, sort: TracksSort) {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if g.tab == ArtistTabId::Appears {
            g.featured_sort = sort;
        } else {
            g.primary_sort = sort;
        }
    }

    pub(crate) fn set_view(&self, view: ArtistTracksViewMode) {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if g.tab == ArtistTabId::Appears {
            g.featured_view = view;
        } else {
            g.primary_view = view;
        }
    }

    pub(crate) fn set_hover_task(&self, task: Option<AbortHandle>) {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(prev) = g.hover_task.take() {
            prev.abort();
        }
        g.hover_task = task;
    }

    pub(crate) fn sync(&self, app: &App, dirty: Dirty) {
        let (id, tab, role, sort, view) = self.active_state();
        let library = app.state::<Library>();
        let store = app.store();

        let Some(id) = id else {
            self.sync_opened(library, HashSet::new());
            self.clear_slices();
            return;
        };

        let fetch_sort = match view {
            ArtistTracksViewMode::Years => TracksSort::Recent,
            ArtistTracksViewMode::List => sort,
        };
        let mut desired = HashSet::from([
            ListKey::Artist { id: id.clone() },
            ListKey::ArtistStar { id: id.clone() },
            ListKey::ArtistWave { id: id.clone() },
            ListKey::ArtistCovers { id: id.clone() },
            ListKey::ArtistTracks {
                id: id.clone(),
                role: ArtistRole::Primary,
                sort: if role == ArtistRole::Primary {
                    fetch_sort
                } else {
                    TracksSort::Popular
                },
            },
        ]);
        if tab == ArtistTabId::Appears {
            desired.insert(ListKey::ArtistTracks {
                id: id.clone(),
                role: ArtistRole::Featured,
                sort: fetch_sort,
            });
        }
        if tab == ArtistTabId::Albums {
            desired.insert(ListKey::ArtistAlbums { id: id.clone() });
        }
        self.sync_opened(library, desired);

        let slices = self.slices.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(s) = slices.as_ref() else {
            return;
        };

        let artist_list = read_list(store, &ListKey::Artist { id: id.clone() });
        let artist = read_artist(&artist_list);
        let covers_count = read_list(store, &ListKey::ArtistCovers { id: id.clone() })
            .items
            .len();

        if dirty.hero {
            set_if_changed(&s.hero, build_hero(store, &id, &artist_list));
        }
        if dirty.tabs {
            set_if_changed(
                &s.tabs,
                build_tabs(artist.as_ref(), covers_count, tab, sort, view),
            );
        }
        let tracks_view = if dirty.tracks || dirty.play {
            Some(build_tracks(store, &id, role, sort, view))
        } else {
            None
        };
        if dirty.tracks
            && let Some(tv) = tracks_view.as_ref()
        {
            set_if_changed(&s.tracks, tv.clone());
        }
        if dirty.covers {
            set_if_changed(&s.covers, build_covers(store, &id));
        }
        if dirty.albums {
            set_if_changed(&s.albums, build_albums(store, &id));
        }
        if dirty.related {
            set_if_changed(&s.related, build_related(&id, artist.as_ref()));
        }
        if dirty.wave || dirty.play {
            let playable: Vec<String> = match tab {
                ArtistTabId::Covers => {
                    read_list(store, &ListKey::ArtistCovers { id: id.clone() }).items
                }
                _ => tracks_view
                    .as_ref()
                    .map(|tv| tv.available.iter().map(|t| t.urn.clone()).collect())
                    .unwrap_or_default(),
            };
            let artist_name = artist.as_ref().map(|a| a.name.as_str()).unwrap_or_default();
            let (wave_view, play_view) = build_wave_and_play(store, &id, artist_name, &playable);
            if dirty.wave {
                set_if_changed(&s.wave, wave_view);
            }
            if dirty.play {
                set_if_changed(&s.play, play_view);
            }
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
        set_if_changed(&s.hero, ArtistHeroView::default());
        set_if_changed(&s.play, ArtistPlayView::default());
        set_if_changed(&s.wave, ArtistWaveView::default());
        set_if_changed(&s.tabs, ArtistTabsView::default());
        set_if_changed(&s.tracks, ArtistTracksView::default());
        set_if_changed(&s.covers, ArtistCoversView::default());
        set_if_changed(&s.albums, ArtistAlbumsView::default());
        set_if_changed(&s.related, ArtistRelatedView::default());
    }
}
