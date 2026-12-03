use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Slice, Store};
use sc_library::{Library, LinkOutcome, ListKey, SearchMode, SearchState, SearchView};
use tokio::task::AbortHandle;

use super::build::{active_query, build_header_view, build_sections, desired_lists};
use super::display::read_search_state;
use super::link::LinkTask;
use super::moments::{build_moments_view, spawn_moment_sync};
use super::types::{
    SearchCollectionsView, SearchHeaderView, SearchLyricsView, SearchMomentsView, SearchResultKind,
    SearchStateView, SearchStripsView, SearchTracksView,
};

pub struct SearchSlices {
    pub(crate) header: Slice<SearchHeaderView>,
    pub(crate) state: Slice<SearchStateView>,
    pub(crate) tracks: Slice<SearchTracksView>,
    pub(crate) lyrics: Slice<SearchLyricsView>,
    pub(crate) strips: Slice<SearchStripsView>,
    pub(crate) collections: Slice<SearchCollectionsView>,
    pub(crate) moments: Slice<SearchMomentsView>,
}

struct State {
    mounted: bool,
    kind: SearchResultKind,
    last_query: String,
    last_mode: SearchMode,
    opened: HashSet<ListKey>,
    link: LinkTask,
    moments_key: String,
    moments_index: usize,
    wave_continued: bool,
    played_moment: Option<String>,
    hover_task: Option<AbortHandle>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mounted: false,
            kind: SearchResultKind::Tracks,
            last_query: String::new(),
            last_mode: SearchMode::Catalog,
            opened: HashSet::new(),
            link: LinkTask::default(),
            moments_key: String::new(),
            moments_index: 0,
            wave_continued: false,
            played_moment: None,
            hover_task: None,
        }
    }
}

#[derive(Clone)]
pub(crate) struct SearchController {
    state: Arc<Mutex<State>>,
    slices: Arc<Mutex<Option<SearchSlices>>>,
}

impl SearchController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
            slices: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn attach(&self, slices: SearchSlices) {
        *self.slices.lock().unwrap_or_else(PoisonError::into_inner) = Some(slices);
    }

    pub(crate) fn is_mounted(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .mounted
    }

    pub(crate) fn set_mounted(&self, mounted: bool) {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        guard.mounted = mounted;
        if !mounted {
            if let Some(task) = guard.hover_task.take() {
                task.abort();
            }
            guard.link.clear();
            guard.played_moment = None;
        }
    }

    pub(crate) fn set_kind(&self, kind: SearchResultKind) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .kind = kind;
    }

    pub(crate) fn set_hover_task(&self, task: Option<AbortHandle>) {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(prev) = guard.hover_task.take() {
            prev.abort();
        }
        guard.hover_task = task;
    }

    pub(crate) fn set_played_moment(&self, urn: Option<String>) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .played_moment = urn;
    }

    pub(crate) fn moments_position(&self) -> (usize, bool) {
        let guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        (guard.moments_index, guard.wave_continued)
    }

    pub(crate) fn step_moments(
        &self,
        store: &Store,
        delta: i32,
    ) -> Option<(usize, SearchMomentsView)> {
        let state = read_search_state(store);
        let (next_idx, wave) = {
            let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let view = build_moments_view(store, &state, guard.moments_index, guard.wave_continued);
            let max_idx = if view.tail {
                view.tracks.len()
            } else {
                view.tracks.len().saturating_sub(1)
            };
            let target =
                (guard.moments_index as i64 + i64::from(delta)).clamp(0, max_idx as i64) as usize;
            if target == guard.moments_index {
                return None;
            }
            guard.moments_index = target;
            (target, guard.wave_continued)
        };
        let next = build_moments_view(store, &state, next_idx, wave);
        Some((next_idx, next))
    }

    pub(crate) fn enable_wave(&self) -> bool {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.wave_continued {
            return false;
        }
        guard.wave_continued = true;
        true
    }

    pub(crate) fn sync(&self, app: &App) {
        let store = app.store();
        let library = app.state::<Library>();
        let search = read_search_state(store);
        self.sync_query_reset(&search, store);
        {
            let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if guard.mounted {
                guard.link.sync(self, app, &search);
            }
        }
        self.sync_opened(library, &search);
        let moments = self.push_all(store, &search);
        spawn_moment_sync(self, app, &search, moments.as_ref());
    }

    pub(crate) fn retry_link(&self, app: &App) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .link
            .clear();
        self.sync(app);
    }

    pub(crate) fn finish_link(&self, app: &App, key: &str, url: &str, outcome: LinkOutcome) {
        let updated = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .link
            .finish(key, url, outcome);
        if updated {
            let search = read_search_state(app.store());
            self.push_all(app.store(), &search);
        }
    }

    fn sync_query_reset(&self, search: &SearchState, store: &Store) {
        let (q, searching) = active_query(search);
        let mkey = format!("{:?}:{q}", search.prefs.mode);
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.last_query != q || guard.last_mode != search.prefs.mode {
            guard.last_query = q.clone();
            guard.last_mode = search.prefs.mode;
            guard.kind = SearchResultKind::Tracks;
        }
        if guard.moments_key != mkey || search.prefs.view != SearchView::Moments || !searching {
            guard.moments_key = mkey;
            guard.wave_continued = false;
            guard.moments_index = if searching && search.prefs.view == SearchView::Moments {
                start_index_for(store, search)
            } else {
                0
            };
        }
    }

    fn sync_opened(&self, library: &Library, search: &SearchState) {
        let (to_open, to_close) = {
            let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let desired = desired_lists(guard.mounted, search, guard.wave_continued);
            let open: Vec<ListKey> = desired.difference(&guard.opened).cloned().collect();
            let close: Vec<ListKey> = guard.opened.difference(&desired).cloned().collect();
            guard.opened = desired;
            (open, close)
        };
        for key in to_open {
            library.open(key);
        }
        for key in to_close {
            library.close(&key);
        }
    }

    pub(crate) fn take_moment_transition(
        &self,
        next_urn: Option<String>,
    ) -> Option<Option<String>> {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        match next_urn {
            Some(urn) if guard.mounted => {
                if guard.played_moment.as_deref() == Some(urn.as_str()) {
                    None
                } else {
                    guard.played_moment = Some(urn.clone());
                    Some(Some(urn))
                }
            }
            _ => guard.played_moment.take().map(|_| None),
        }
    }

    pub(crate) fn push_all(
        &self,
        store: &Store,
        search: &SearchState,
    ) -> Option<SearchMomentsView> {
        let (mounted, kind, link, m_idx, wave) = {
            let guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            (
                guard.mounted,
                guard.kind,
                guard.link.view.clone(),
                guard.moments_index,
                guard.wave_continued,
            )
        };
        let slices = self.slices.lock().unwrap_or_else(PoisonError::into_inner);
        let s = slices.as_ref()?;
        set_if_changed(&s.header, build_header_view(store, search, kind, link));
        if !mounted {
            return None;
        }
        let sections = build_sections(store, search, kind);
        set_if_changed(&s.state, sections.state);
        set_if_changed(&s.tracks, sections.tracks);
        set_if_changed(&s.lyrics, sections.lyrics);
        set_if_changed(&s.strips, sections.strips);
        set_if_changed(&s.collections, sections.collections);
        let moments = build_moments_view(store, search, m_idx, wave);
        set_if_changed(&s.moments, moments.clone());
        Some(moments)
    }
}

fn set_if_changed<T: PartialEq + Clone + serde::Serialize + Send + Sync + 'static>(
    slice: &Slice<T>,
    next: T,
) {
    if slice.read(|cur| *cur != next) {
        slice.set(next);
    }
}

fn start_index_for(store: &Store, search: &SearchState) -> usize {
    let Some(from) = search.from.as_deref() else {
        return 0;
    };
    let view = build_moments_view(store, search, 0, false);
    view.tracks.iter().position(|t| t.urn == from).unwrap_or(0)
}
