use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{Slice, Store};
use sc_library::{Library, ListKey, Stats, StatsPeriod};

use super::args::LibraryMountMode;
use super::collection::build_collection_view;
use super::hub::build_hub_view;
use super::layout::{build_layout_view, read_list};
use super::types::{LibraryCollectionView, LibraryHubView, LibraryLayoutView, LibrarySection};
use super::watch::desired_lists;

pub struct LibrarySlices {
    pub(crate) layout: Slice<LibraryLayoutView>,
    pub(crate) hub: Slice<LibraryHubView>,
    pub(crate) collection: Slice<LibraryCollectionView>,
}

struct MountState {
    mode: LibraryMountMode,
    section: LibrarySection,
    genre: Option<String>,
    filter: String,
    stats_period: StatsPeriod,
    prev_stats: Option<Stats>,
    opened: HashSet<ListKey>,
}

impl Default for MountState {
    fn default() -> Self {
        Self {
            mode: LibraryMountMode::None,
            section: LibrarySection::Likes,
            genre: None,
            filter: String::new(),
            stats_period: StatsPeriod::Month,
            prev_stats: None,
            opened: HashSet::new(),
        }
    }
}

#[derive(Clone)]
pub(crate) struct LibraryController {
    state: Arc<Mutex<MountState>>,
    slices: Arc<Mutex<Option<LibrarySlices>>>,
}

impl LibraryController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(MountState::default())),
            slices: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn attach(&self, slices: LibrarySlices) {
        *self.slices.lock().unwrap_or_else(PoisonError::into_inner) = Some(slices);
    }

    pub(crate) fn hub_genre(&self) -> Option<String> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .genre
            .clone()
    }

    pub(crate) fn filter(&self) -> String {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .filter
            .clone()
    }

    pub(crate) fn section(&self) -> LibrarySection {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .section
    }

    pub(crate) fn stats_period(&self) -> StatsPeriod {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .stats_period
    }

    pub(crate) fn mode(&self) -> LibraryMountMode {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .mode
    }

    pub(crate) fn set_mount(&self, mode: LibraryMountMode, section: Option<LibrarySection>) {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let section_changed = section.is_some_and(|s| s != guard.section);
        let mode_changed = mode != guard.mode;
        guard.mode = mode;
        if let Some(sec) = section {
            guard.section = sec;
        }
        if section_changed || mode_changed {
            guard.filter.clear();
        }
    }

    pub(crate) fn set_genre(&self, genre: Option<String>) {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        guard.genre = genre.filter(|g| !g.trim().is_empty());
    }

    pub(crate) fn set_filter(&self, query: String) {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        guard.filter = query;
    }

    pub(crate) fn set_stats_period(&self, period: StatsPeriod) {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        guard.stats_period = period;
    }

    pub(crate) fn sync_opened(&self, store: &Store, library: &Library) {
        let layout = build_layout_view(store);
        let desired = {
            let guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            desired_lists(&layout, guard.mode, guard.section, guard.stats_period)
        };
        let (to_open, to_close) = {
            let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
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

    pub(crate) fn pump_filter_pages(&self, store: &Store, library: &Library) {
        let (mode, section, filter) = {
            let guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            (guard.mode, guard.section, guard.filter.clone())
        };
        if mode != LibraryMountMode::Collection || filter.trim().is_empty() {
            return;
        }
        let keys: &[ListKey] = match section {
            LibrarySection::Likes => &[ListKey::Likes],
            LibrarySection::Superlikes => &[ListKey::Superlikes],
            LibrarySection::Dislikes => &[ListKey::Dislikes],
            LibrarySection::Following => &[ListKey::Followings],
            LibrarySection::Playlists => &[ListKey::MyPlaylists, ListKey::LikedPlaylists],
            LibrarySection::History | LibrarySection::Stats => &[],
        };
        for key in keys {
            let list = read_list(store, key);
            if list.more && !list.loading_more {
                library.more(key);
            }
        }
    }

    pub(crate) fn push_hub(&self, store: &Store, library: &Library) {
        let layout = build_layout_view(store);
        let genre = self.hub_genre();
        let next = build_hub_view(store, library, &layout, genre.as_deref());
        let slices = self.slices.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(s) = slices.as_ref()
            && s.hub.read(|cur| *cur != next)
        {
            s.hub.set(next);
        }
    }

    pub(crate) fn push_collection(&self, store: &Store, library: &Library) {
        let layout = build_layout_view(store);
        let (section, filter, period, prev_stats) = {
            let guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            (
                guard.section,
                guard.filter.clone(),
                guard.stats_period,
                guard.prev_stats.clone(),
            )
        };
        let next = build_collection_view(
            store,
            library,
            &layout,
            section,
            &filter,
            period,
            prev_stats.as_ref(),
        );
        if !next.stats_placeholder
            && let Some(stats) = &next.stats
        {
            let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            guard.prev_stats = Some(stats.clone());
        }
        let slices = self.slices.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(s) = slices.as_ref()
            && s.collection.read(|cur| *cur != next)
        {
            s.collection.set(next);
        }
    }
}
