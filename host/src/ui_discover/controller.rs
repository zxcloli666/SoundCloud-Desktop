use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::App;
use sc_library::{AlbumSort, ArtistSort, DiscoverChartWindow, ListKey};
use sc_model::Track;

use super::build_atlas::build_atlas;
use super::build_catalog::{TAGS_LIMIT, catalog_list_key, sanitize_query};
use super::build_charts::{charts_key, read_charts_tracks};
use super::build_territory::vibe_key;
use super::effects::{DiscoverSlices, SyncSnap, apply_lists, diff_lists, push_slices};
use super::state::{State, params_of, set_eq};
use super::types::{DiscoverAlbumKindFilter, DiscoverAlbumMode, DiscoverStationTab, DiscoverTab};
use super::watch::Dirty;

const QUERY_DEBOUNCE: Duration = Duration::from_millis(220);

#[derive(Clone)]
pub(crate) struct DiscoverController {
    state: Arc<Mutex<State>>,
}

impl DiscoverController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
        }
    }

    pub(crate) fn attach(&self, slices: DiscoverSlices) {
        self.lock().slices = Some(slices);
    }

    pub(crate) fn set_mounted(&self, app: &App, mounted: bool) {
        let mut g = self.lock();
        if g.mounted == mounted {
            return;
        }
        g.mounted = mounted;
        if !mounted {
            if let Some(t) = g.query_task.take() {
                t.abort();
            }
            g.vibe_query = None;
        }
        reconcile_lists(&mut g, app);
        if mounted {
            sync_locked(&mut g, app, Dirty::all());
        }
    }

    pub(crate) fn select_genre(&self, app: &App, genre: String) {
        let changed = self.mutate(|g| {
            if g.active_genre.as_deref() == Some(genre.as_str()) {
                return false;
            }
            g.active_genre = Some(genre);
            true
        });
        if changed {
            self.sync(
                app,
                Dirty {
                    atlas: true,
                    territory: true,
                    ..Dirty::default()
                },
            );
        }
    }

    pub(crate) fn set_atlas_box(&self, app: &App, width: u32, height: u32) {
        let q = |v: u32, lo: u32, hi: u32| ((v.clamp(lo, hi) + 2) / 4 * 4) as f32;
        let next = (q(width, 240, 1600), q(height, 200, 800));
        if self.mutate(|g| set_eq(&mut g.atlas_box, next)) {
            self.sync(app, Dirty::atlas_only());
        }
    }

    pub(crate) fn set_station_tab(&self, app: &App, tab: DiscoverStationTab) {
        if self.mutate(|g| set_eq(&mut g.active_station_tab, Some(tab))) {
            self.sync(app, Dirty::stations_only());
        }
    }

    pub(crate) fn set_tab(&self, app: &App, tab: DiscoverTab) {
        if self.mutate(|g| set_eq(&mut g.tab, tab)) {
            self.refresh_catalog(app);
        }
    }

    pub(crate) fn set_query(&self, app: &App, query: String) {
        let immediate = query.trim().is_empty();
        let mut g = self.lock();
        if g.query == query {
            return;
        }
        g.query = query.clone();
        if let Some(prev) = g.query_task.take() {
            prev.abort();
        }
        if immediate {
            g.applied_query = None;
        } else {
            let this = self.clone();
            let app_bg = app.clone();
            let target = query;
            let task = app.runtime().spawn(async move {
                tokio::time::sleep(QUERY_DEBOUNCE).await;
                this.apply_query(&app_bg, target);
            });
            g.query_task = Some(task.abort_handle());
        }
        if immediate {
            reconcile_lists(&mut g, app);
        }
        sync_locked(&mut g, app, Dirty::catalog_only());
    }

    fn apply_query(&self, app: &App, query: String) {
        let mut g = self.lock();
        if !g.mounted || g.query != query {
            return;
        }
        if set_eq(&mut g.applied_query, sanitize_query(&query)) {
            reconcile_lists(&mut g, app);
            sync_locked(&mut g, app, Dirty::catalog_only());
        }
    }

    pub(crate) fn set_album_mode(&self, app: &App, mode: DiscoverAlbumMode) {
        let changed = self.mutate(|g| {
            let m = set_eq(&mut g.album_mode, mode);
            let q = if mode == DiscoverAlbumMode::Feed && !g.query.is_empty() {
                if let Some(prev) = g.query_task.take() {
                    prev.abort();
                }
                g.query.clear();
                g.applied_query = None;
                true
            } else {
                false
            };
            m || q
        });
        if changed {
            self.refresh_catalog(app);
        }
    }

    pub(crate) fn set_album_kind(&self, app: &App, kind: DiscoverAlbumKindFilter) {
        if self.mutate(|g| set_eq(&mut g.album_kind, kind)) {
            self.refresh_catalog(app);
        }
    }

    pub(crate) fn set_album_sort(&self, app: &App, sort: AlbumSort) {
        let changed = self.mutate(|g| {
            let m = set_eq(&mut g.album_mode, DiscoverAlbumMode::Catalog);
            let s = set_eq(&mut g.album_sort, sort);
            m || s
        });
        if changed {
            self.refresh_catalog(app);
        }
    }

    pub(crate) fn set_artist_sort(&self, app: &App, sort: ArtistSort) {
        if self.mutate(|g| set_eq(&mut g.artist_sort, sort)) {
            self.refresh_catalog(app);
        }
    }

    pub(crate) fn set_artist_tag(&self, app: &App, tag: String) {
        let normalized = if tag.trim().is_empty() {
            "all".into()
        } else {
            tag
        };
        if self.mutate(|g| set_eq(&mut g.artist_tag, normalized)) {
            self.refresh_catalog(app);
        }
    }

    pub(crate) fn set_charts_window(&self, app: &App, window: DiscoverChartWindow) {
        let mut g = self.lock();
        if !set_eq(&mut g.charts_window, window) {
            return;
        }
        reconcile_lists(&mut g, app);
        sync_locked(&mut g, app, Dirty::charts_only());
    }

    pub(crate) fn charts_tracks(&self, app: &App) -> Vec<Track> {
        let window = self.lock().charts_window;
        read_charts_tracks(app.store(), window)
    }

    pub(crate) fn active_node_info(&self, app: &App) -> Option<(String, bool)> {
        let (surprising, active, atlas_box) = {
            let g = self.lock();
            (g.surprising, g.active_genre.clone(), g.atlas_box)
        };
        let atlas = build_atlas(app.store(), surprising, active.as_deref(), atlas_box);
        let node = atlas
            .active_genre
            .as_deref()
            .and_then(|k| atlas.nodes.iter().find(|n| n.key == k))
            .or_else(|| atlas.nodes.first())?;
        Some((node.query.clone(), node.in_taste))
    }

    pub(crate) fn current_tab(&self) -> DiscoverTab {
        self.lock().tab
    }

    pub(crate) fn current_vibe_key(&self) -> Option<ListKey> {
        self.lock().vibe_query.as_deref().map(vibe_key)
    }

    pub(crate) fn begin_surprise(&self, app: &App) -> bool {
        let started = self.mutate(|g| {
            !g.surprising && {
                g.surprising = true;
                true
            }
        });
        if started {
            self.sync(app, Dirty::atlas_only());
        }
        started
    }

    pub(crate) fn end_surprise(&self, app: &App) {
        self.mutate(|g| set_eq(&mut g.surprising, false));
        self.sync(app, Dirty::atlas_only());
    }

    pub(crate) fn active_catalog_key(&self) -> ListKey {
        catalog_list_key(&params_of(&self.lock()))
    }

    fn refresh_catalog(&self, app: &App) {
        let mut g = self.lock();
        reconcile_lists(&mut g, app);
        sync_locked(&mut g, app, Dirty::catalog_only());
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn mutate(&self, f: impl FnOnce(&mut State) -> bool) -> bool {
        let mut g = self.lock();
        f(&mut g)
    }

    pub(crate) fn sync(&self, app: &App, dirty: Dirty) {
        sync_locked(&mut self.lock(), app, dirty);
    }
}

fn reconcile_lists(g: &mut State, app: &App) {
    let mut desired = HashSet::new();
    if g.mounted {
        desired.insert(ListKey::DiscoverSummary);
        desired.insert(ListKey::Featured);
        desired.insert(ListKey::DiscoverSpotlight { limit: None });
        desired.insert(ListKey::HomeWave);
        desired.insert(ListKey::DiscoverFeed);
        desired.insert(ListKey::DiscoverTags { limit: TAGS_LIMIT });
        desired.insert(catalog_list_key(&params_of(g)));
        desired.insert(charts_key(g.charts_window));
        if let Some(q) = &g.vibe_query {
            desired.insert(vibe_key(q));
        }
    }
    let (to_open, to_close) = diff_lists(&mut g.opened, desired);
    apply_lists(app, to_open, to_close);
}

fn sync_locked(g: &mut State, app: &App, dirty: Dirty) {
    if !dirty.any() || !g.mounted || !app.drawing() {
        return;
    }
    let Some(slices) = g.slices.as_ref() else {
        return;
    };
    let snap = SyncSnap {
        surprising: g.surprising,
        active_genre: g.active_genre.as_deref(),
        atlas_box: g.atlas_box,
        active_station_tab: g.active_station_tab,
        catalog: params_of(g),
        charts_window: g.charts_window,
    };
    let vibe_needed = push_slices(slices, app, dirty, &snap);
    if (dirty.atlas || dirty.territory) && set_eq(&mut g.vibe_query, vibe_needed) {
        reconcile_lists(g, app);
    }
}
