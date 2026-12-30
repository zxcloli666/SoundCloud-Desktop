use std::collections::HashSet;

use sc_app::Slice;
use sc_library::{ListKey, SearchMode, SearchPrefs, SearchState, find_soundcloud_link};
use tokio::task::AbortHandle;

use super::link::LinkTask;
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

#[derive(Clone, PartialEq, Eq)]
pub(super) struct SearchSig {
    settled: String,
    prefs: SearchPrefs,
    history: Vec<String>,
    typed_is_link: bool,
    settled_matches_typed: bool,
}

impl SearchSig {
    pub(super) fn changes_hover(&self, next: &Self) -> bool {
        self.prefs != next.prefs || self.settled != next.settled || !next.settled_matches_typed
    }

    pub(super) fn from_state(search: &SearchState) -> Self {
        let typed = search.typed.text.trim();
        let settled = search.typed.settled.trim();
        Self {
            settled: settled.to_owned(),
            prefs: search.prefs.clone(),
            history: search.history.clone(),
            typed_is_link: find_soundcloud_link(typed).is_some(),
            settled_matches_typed: settled == typed,
        }
    }
}

pub(super) struct State {
    pub(super) mounted: bool,
    pub(super) kind: SearchResultKind,
    pub(super) last_query: String,
    pub(super) last_mode: SearchMode,
    pub(super) last_search_sig: Option<SearchSig>,
    pub(super) opened: HashSet<ListKey>,
    pub(super) link: LinkTask,
    pub(super) moments_key: String,
    pub(super) moments_index: usize,
    pub(super) wave_continued: bool,
    pub(super) played_moment: Option<String>,
    pub(super) hover_revision: u64,
    pub(super) hover_task: Option<crate::ui_hover::HoverTask>,
    pub(super) moment_task: Option<AbortHandle>,
    pub(super) slices: Option<SearchSlices>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mounted: false,
            kind: SearchResultKind::Tracks,
            last_query: String::new(),
            last_mode: SearchMode::Catalog,
            last_search_sig: None,
            opened: HashSet::new(),
            link: LinkTask::default(),
            moments_key: String::new(),
            moments_index: 0,
            wave_continued: false,
            played_moment: None,
            hover_revision: 0,
            hover_task: None,
            moment_task: None,
            slices: None,
        }
    }
}

impl State {
    pub(super) fn cancel_hover(&mut self) {
        self.hover_revision = self.hover_revision.wrapping_add(1);
        if let Some(task) = self.hover_task.take() {
            task.cancel();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sc_library::{SearchLayout, SearchView};

    #[test]
    fn changing_query_or_switching_layout_invalidates_hover_but_history_does_not() {
        let mut search = SearchState::default();
        search.typed.text = "first".into();
        search.typed.settled = "first".into();
        let sig = SearchSig::from_state(&search);
        search.history.push("other".into());
        assert!(!sig.changes_hover(&SearchSig::from_state(&search)));
        search.typed.text = "second".into();
        assert!(sig.changes_hover(&SearchSig::from_state(&search)));
        search.typed.text = "first".into();
        search.prefs.layout = SearchLayout::List;
        assert!(sig.changes_hover(&SearchSig::from_state(&search)));
        search.prefs.layout = SearchLayout::Tiles;
        search.prefs.view = SearchView::Moments;
        assert!(sig.changes_hover(&SearchSig::from_state(&search)));
    }
}
