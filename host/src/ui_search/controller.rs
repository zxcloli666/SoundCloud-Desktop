use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use sc_app::{App, Store};
use sc_library::{Library, LinkOutcome, SearchState, SearchView};

use super::build::{active_query, build_header_view, build_sections, desired_lists};
use super::display::read_search_state;
use super::moments::{build_moments_view, start_index_for, sync_moment_locked};
pub use super::state::SearchSlices;
use super::state::State;
use super::types::{SearchMomentsView, SearchResultKind};

#[derive(Clone)]
pub(crate) struct SearchController {
    state: Arc<Mutex<State>>,
}

impl SearchController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
        }
    }

    pub(super) fn lock_state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn attach(&self, slices: SearchSlices) {
        self.lock_state().slices = Some(slices);
    }

    pub(crate) fn is_mounted(&self) -> bool {
        self.lock_state().mounted
    }

    pub(crate) fn set_mounted(&self, mounted: bool) {
        let mut guard = self.lock_state();
        guard.mounted = mounted;
        if !mounted {
            guard.cancel_hover();
            if let Some(task) = guard.moment_task.take() {
                task.abort();
            }
            guard.link.clear();
            guard.played_moment = None;
        }
    }

    pub(crate) fn set_kind(&self, kind: SearchResultKind) {
        let mut state = self.lock_state();
        state.cancel_hover();
        state.kind = kind;
    }

    pub(crate) fn abort_moment_task(&self) {
        if let Some(task) = self.lock_state().moment_task.take() {
            task.abort();
        }
    }

    pub(crate) fn moments_position(&self) -> (usize, bool) {
        let guard = self.lock_state();
        (guard.moments_index, guard.wave_continued)
    }

    pub(crate) fn enable_wave(&self) -> bool {
        let mut guard = self.lock_state();
        if guard.wave_continued {
            return false;
        }
        guard.wave_continued = true;
        true
    }

    pub(crate) fn sync(&self, app: &App) {
        self.sync_batch(app, false);
    }

    pub(crate) fn sync_batch(&self, app: &App, only_search_key: bool) {
        let store = app.store();
        let mut guard = self.lock_state();
        let search = read_search_state(store);
        let sig = super::state::SearchSig::from_state(&search);
        if only_search_key && guard.last_search_sig.as_ref() == Some(&sig) {
            return;
        }
        if guard
            .last_search_sig
            .as_ref()
            .is_some_and(|prev| prev.changes_hover(&sig))
        {
            guard.cancel_hover();
        }
        guard.last_search_sig = Some(sig);
        sync_query_reset(&mut guard, &search, store);
        if guard.mounted {
            guard.link.sync(self, app, &search);
        }
        sync_opened(&mut guard, app.state::<Library>(), &search);
        let moments = push_all_locked(&guard, store, &search);
        sync_moment_locked(&mut guard, app, &search, moments.as_ref());
    }

    pub(crate) fn push_all(&self, store: &Store) {
        let guard = self.lock_state();
        let search = read_search_state(store);
        push_all_locked(&guard, store, &search);
    }

    pub(crate) fn retry_link(&self, app: &App) {
        self.lock_state().link.clear();
        self.sync(app);
    }

    pub(crate) fn finish_link(&self, app: &App, key: &str, url: &str, outcome: LinkOutcome) {
        let mut guard = self.lock_state();
        if guard.link.finish(key, url, outcome) {
            let search = read_search_state(app.store());
            push_all_locked(&guard, app.store(), &search);
        }
    }
}

fn sync_query_reset(g: &mut State, search: &SearchState, store: &Store) {
    let (q, searching) = active_query(search);
    let mkey = format!("{:?}:{q}", search.prefs.mode);
    let changed = g.last_query != q || g.last_mode != search.prefs.mode;
    if changed {
        g.last_query = q.clone();
        g.last_mode = search.prefs.mode;
        g.kind = SearchResultKind::Tracks;
    }
    if g.moments_key != mkey || search.prefs.view != SearchView::Moments || !searching {
        g.moments_key = mkey;
        g.wave_continued = false;
        g.moments_index = if searching && search.prefs.view == SearchView::Moments {
            start_index_for(store, search)
        } else {
            0
        };
    }
}

fn sync_opened(g: &mut State, library: &Library, search: &SearchState) {
    let desired = desired_lists(g.mounted, search, g.wave_continued);
    for key in desired.difference(&g.opened) {
        library.open(key.clone());
    }
    for key in g.opened.difference(&desired) {
        library.close(key);
    }
    g.opened = desired;
}

pub(super) fn push_all_locked(
    g: &State,
    store: &Store,
    search: &SearchState,
) -> Option<SearchMomentsView> {
    let s = g.slices.as_ref()?;
    set_if_changed(
        &s.header,
        build_header_view(store, search, g.kind, g.link.view.clone()),
    );
    if !g.mounted {
        return None;
    }
    let sections = build_sections(store, search, g.kind);
    set_if_changed(&s.state, sections.state);
    set_if_changed(&s.tracks, sections.tracks);
    set_if_changed(&s.lyrics, sections.lyrics);
    set_if_changed(&s.strips, sections.strips);
    set_if_changed(&s.collections, sections.collections);
    let moments = build_moments_view(store, search, g.moments_index, g.wave_continued);
    set_if_changed(&s.moments, moments.clone());
    Some(moments)
}

fn set_if_changed<T: PartialEq + Clone + serde::Serialize + Send + Sync + 'static>(
    slice: &sc_app::Slice<T>,
    next: T,
) {
    if slice.read(|cur| *cur != next) {
        slice.set(next);
    }
}

#[cfg(test)]
mod tests {
    use super::SearchController;

    #[tokio::test]
    async fn leaving_search_cancels_pending_hover_even_after_immediate_reopen() {
        let search = SearchController::new();
        search.set_mounted(true);
        let pending = tokio::spawn(std::future::pending::<()>());
        search.lock_state().hover_task =
            Some(crate::ui_hover::HoverTask::pending(pending.abort_handle()));
        search.set_mounted(false);
        search.set_mounted(true);
        assert!(search.lock_state().hover_task.is_none());
        let result = tokio::time::timeout(std::time::Duration::from_secs(2), pending).await;
        assert!(matches!(result, Ok(Err(err)) if err.is_cancelled()));
    }
}
