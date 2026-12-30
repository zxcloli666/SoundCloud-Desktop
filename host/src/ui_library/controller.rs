use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{Slice, Store};
use sc_library::{Library, ListKey, Stats, StatsPeriod};

use super::args::LibraryMountMode;
use super::collection::build_collection_view;
use super::hub::build_hub_view;
use super::layout::{AuthSnap, build_layout_view, read_list, read_slice};
use super::releases::{LibraryReleasesView, ReleaseFeedFilter, build_releases_view};
use super::types::{LibraryCollectionView, LibraryHubView, LibraryLayoutView, LibrarySection};
use super::watch::desired_lists;

pub struct LibrarySlices {
    pub(crate) layout: Slice<LibraryLayoutView>,
    pub(crate) hub: Slice<LibraryHubView>,
    pub(crate) collection: Slice<LibraryCollectionView>,
    pub(crate) releases: Slice<LibraryReleasesView>,
}

struct MountState {
    mode: LibraryMountMode,
    section: LibrarySection,
    genre: Option<String>,
    filter: String,
    genres: Vec<String>,
    releases_filter: ReleaseFeedFilter,
    stats_period: StatsPeriod,
    prev_stats: Option<Stats>,
    opened: HashSet<ListKey>,
    slices: Option<LibrarySlices>,
}

impl Default for MountState {
    fn default() -> Self {
        Self {
            mode: LibraryMountMode::None,
            section: LibrarySection::Likes,
            genre: None,
            filter: String::new(),
            genres: Vec::new(),
            releases_filter: ReleaseFeedFilter::All,
            stats_period: StatsPeriod::Month,
            prev_stats: None,
            opened: HashSet::new(),
            slices: None,
        }
    }
}

#[derive(Clone)]
pub(crate) struct LibraryController {
    state: Arc<Mutex<MountState>>,
}

impl LibraryController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(MountState::default())),
        }
    }

    pub(crate) fn attach(&self, slices: LibrarySlices) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .slices = Some(slices);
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

    pub(crate) fn genres(&self) -> Vec<String> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .genres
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
            guard.genres.clear();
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

    pub(crate) fn set_genres(&self, genres: Vec<String>) {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        guard.genres = genres
            .into_iter()
            .map(|g| g.trim().to_owned())
            .filter(|g| !g.is_empty())
            .collect();
    }

    pub(crate) fn set_stats_period(&self, period: StatsPeriod) {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        guard.stats_period = period;
    }

    pub(crate) fn set_releases_filter(&self, filter: ReleaseFeedFilter) {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        guard.releases_filter = filter;
    }

    pub(crate) fn push_releases(&self, store: &Store) {
        let guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let list = read_list(store, &ListKey::Releases);
        let auth = read_slice::<AuthSnap>(store, sc_auth::SLICE_KEY);
        let followings = read_list(store, &ListKey::Followings);
        let has_followings = auth
            .user
            .as_ref()
            .and_then(|u| u.followings_count)
            .unwrap_or(0)
            > 0
            || !followings.items.is_empty();
        let next = build_releases_view(store, &list, guard.releases_filter, has_followings);
        if let Some(s) = guard.slices.as_ref()
            && s.releases.read(|cur| *cur != next)
        {
            s.releases.set(next);
        }
    }

    pub(crate) fn sync_opened(&self, store: &Store, library: &Library) {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let layout = build_layout_view(store);
        let liked_albums = library.liked_catalog_albums();
        let desired = desired_lists(
            &layout,
            guard.mode,
            guard.section,
            guard.stats_period,
            &liked_albums,
        );
        for key in desired.difference(&guard.opened) {
            library.open(key.clone());
        }
        for key in guard.opened.difference(&desired) {
            library.close(key);
        }
        guard.opened = desired;
    }

    pub(crate) fn pump_filter_pages(&self, store: &Store, library: &Library) {
        let (mode, section, filter, has_genres) = {
            let guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            (
                guard.mode,
                guard.section,
                guard.filter.clone(),
                !guard.genres.is_empty(),
            )
        };
        if mode != LibraryMountMode::Collection {
            return;
        }
        let always_pump = section == LibrarySection::Playlists;
        if !always_pump && filter.trim().is_empty() && !has_genres {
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
        let guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let layout = build_layout_view(store);
        let next = build_hub_view(store, library, &layout, guard.genre.as_deref());
        if let Some(s) = guard.slices.as_ref()
            && s.hub.read(|cur| *cur != next)
        {
            s.hub.set(next);
        }
    }

    pub(crate) fn push_collection(&self, store: &Store, library: &Library) {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let layout = build_layout_view(store);
        let next = build_collection_view(
            store,
            library,
            &layout,
            guard.section,
            super::collection::CollectionFilter {
                query: &guard.filter,
                genres: &guard.genres,
            },
            guard.stats_period,
            guard.prev_stats.as_ref(),
        );
        if !next.stats_placeholder
            && let Some(stats) = &next.stats
        {
            guard.prev_stats = Some(stats.clone());
        }
        if let Some(s) = guard.slices.as_ref()
            && s.collection.read(|cur| *cur != next)
        {
            s.collection.set(next);
        }
    }
}
