use std::collections::HashSet;

use sc_app::Slice;
use sc_library::{ListKey, SearchMode};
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

pub(super) struct State {
    pub(super) mounted: bool,
    pub(super) kind: SearchResultKind,
    pub(super) last_query: String,
    pub(super) last_mode: SearchMode,
    pub(super) opened: HashSet<ListKey>,
    pub(super) link: LinkTask,
    pub(super) moments_key: String,
    pub(super) moments_index: usize,
    pub(super) wave_continued: bool,
    pub(super) played_moment: Option<String>,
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
            opened: HashSet::new(),
            link: LinkTask::default(),
            moments_key: String::new(),
            moments_index: 0,
            wave_continued: false,
            played_moment: None,
            moment_task: None,
            slices: None,
        }
    }
}
