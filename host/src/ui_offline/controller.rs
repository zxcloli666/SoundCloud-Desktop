use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Family, Slice};
use sc_cache::{Cache, CacheInventoryEntry, OfflineView, TranscodeStatus};
use sc_model::Track;
use tokio::sync::Notify;

use super::publish::{publish_if_mounted, publish_state, update_and_publish};
use super::sync::{TrackSyncStamp, prune_track_cache};
use super::types::{
    OfflineCollectionsView, OfflineErrorCode, OfflineFilterMode, OfflineForgeView, OfflineHeadView,
    OfflineSection, OfflineSortMode, OfflineStorageView, OfflineToolbarView, OfflineTrackItem,
    OfflineTrackListView,
};

pub struct OfflineSlices {
    pub(crate) head: Slice<OfflineHeadView>,
    pub(crate) forge: Slice<OfflineForgeView>,
    pub(crate) storage: Slice<OfflineStorageView>,
    pub(crate) toolbar: Slice<OfflineToolbarView>,
    pub(crate) collections: Slice<OfflineCollectionsView>,
    pub(crate) list: Slice<OfflineTrackListView>,
    pub(crate) tracks: Family<OfflineTrackItem>,
}

pub struct OfflineData {
    pub(crate) mounted: bool,
    pub(crate) loading: bool,
    pub(crate) clearing: bool,
    pub(crate) error: Option<OfflineErrorCode>,
    pub(crate) storage_error: Option<OfflineErrorCode>,
    pub(crate) section: OfflineSection,
    pub(crate) user_picked_section: bool,
    pub(crate) open_scope: Option<String>,
    pub(crate) sort: OfflineSortMode,
    pub(crate) filter: OfflineFilterMode,
    pub(crate) query: String,
    pub(crate) inventory: Vec<CacheInventoryEntry>,
    pub(crate) liked_tracks: Vec<Arc<Track>>,
    pub(crate) track_by_urn: HashMap<String, Arc<Track>>,
    pub(crate) kept_urns: HashSet<String>,
    pub(crate) offline: OfflineView,
    pub(crate) forge: TranscodeStatus,
    pub(crate) playable_tracks: Vec<Arc<Track>>,
    pub(crate) sync_stamps: HashMap<String, TrackSyncStamp>,
}

impl Default for OfflineData {
    fn default() -> Self {
        Self {
            mounted: false,
            loading: true,
            clearing: false,
            error: None,
            storage_error: None,
            section: OfflineSection::Likes,
            user_picked_section: false,
            open_scope: None,
            sort: OfflineSortMode::Custom,
            filter: OfflineFilterMode::All,
            query: String::new(),
            inventory: Vec::new(),
            liked_tracks: Vec::new(),
            track_by_urn: HashMap::new(),
            kept_urns: HashSet::new(),
            offline: OfflineView::default(),
            forge: TranscodeStatus::default(),
            playable_tracks: Vec::new(),
            sync_stamps: HashMap::new(),
        }
    }
}

#[derive(Default)]
struct RefreshGate {
    in_flight: bool,
    dirty: bool,
    epoch: u64,
}

#[derive(Clone)]
pub(crate) struct OfflineController {
    pub(crate) data: Arc<Mutex<OfflineData>>,
    pub(crate) slices: Arc<Mutex<Option<OfflineSlices>>>,
    gate: Arc<Mutex<RefreshGate>>,
    done: Arc<Notify>,
}

impl OfflineController {
    pub(crate) fn new() -> Self {
        Self {
            data: Arc::new(Mutex::new(OfflineData::default())),
            slices: Arc::new(Mutex::new(None)),
            gate: Arc::new(Mutex::new(RefreshGate::default())),
            done: Arc::new(Notify::new()),
        }
    }

    pub(crate) fn attach(&self, slices: OfflineSlices) {
        *self.slices.lock().unwrap_or_else(PoisonError::into_inner) = Some(slices);
    }

    pub(crate) fn is_mounted(&self) -> bool {
        self.data
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .mounted
    }

    pub(crate) fn request_refresh(&self, app: &App) {
        {
            let mut gate = self.gate.lock().unwrap_or_else(PoisonError::into_inner);
            if gate.in_flight {
                gate.dirty = true;
                return;
            }
            gate.in_flight = true;
            gate.dirty = false;
        }
        let controller = self.clone();
        let rt = app.runtime().clone();
        let app = app.clone();
        rt.spawn(async move {
            controller.drain_refresh_loop(&app).await;
        });
    }

    pub(crate) async fn refresh_inventory(&self, app: &App) {
        let target = {
            let mut gate = self.gate.lock().unwrap_or_else(PoisonError::into_inner);
            if gate.in_flight {
                gate.dirty = true;
                Some(gate.epoch + 1)
            } else {
                gate.in_flight = true;
                gate.dirty = false;
                None
            }
        };
        if let Some(wait_epoch) = target {
            loop {
                let notified = self.done.notified();
                {
                    let gate = self.gate.lock().unwrap_or_else(PoisonError::into_inner);
                    if gate.epoch >= wait_epoch || (!gate.in_flight && !gate.dirty) {
                        return;
                    }
                }
                notified.await;
            }
        }
        self.drain_refresh_loop(app).await;
    }

    async fn drain_refresh_loop(&self, app: &App) {
        loop {
            self.run_refresh_once(app).await;
            let again = {
                let mut gate = self.gate.lock().unwrap_or_else(PoisonError::into_inner);
                gate.epoch = gate.epoch.saturating_add(1);
                if gate.dirty && self.is_mounted() && app.drawing() {
                    gate.dirty = false;
                    true
                } else {
                    gate.dirty = false;
                    gate.in_flight = false;
                    false
                }
            };
            self.done.notify_waiters();
            if !again {
                return;
            }
        }
    }

    async fn run_refresh_once(&self, app: &App) {
        let (known_urns, prev_liked_urns) = {
            let d = self.data.lock().unwrap_or_else(PoisonError::into_inner);
            (
                d.track_by_urn.keys().cloned().collect::<HashSet<String>>(),
                d.offline.liked_urns.clone(),
            )
        };
        let cache = app.state::<Cache>().clone();
        let loaded = tokio::task::spawn_blocking(move || {
            let inventory = cache.cache_inventory();
            let offline = cache.offline_view();
            let liked_changed = offline.liked_urns != prev_liked_urns || known_urns.is_empty();
            let liked = liked_changed.then(|| cache.offline_liked_tracks());
            let kept: HashSet<String> = cache.offline_kept().into_iter().collect();
            let mut missing_urns: Vec<String> = Vec::new();
            let mut seen: HashSet<&str> = HashSet::new();
            for entry in &inventory {
                if !known_urns.contains(&entry.urn) && seen.insert(entry.urn.as_str()) {
                    missing_urns.push(entry.urn.clone());
                }
            }
            for col in &offline.collections {
                for urn in &col.track_urns {
                    if !known_urns.contains(urn) && seen.insert(urn.as_str()) {
                        missing_urns.push(urn.clone());
                    }
                }
            }
            for urn in &offline.pinned_urns {
                if !known_urns.contains(urn) && seen.insert(urn.as_str()) {
                    missing_urns.push(urn.clone());
                }
            }
            let resolved = if missing_urns.is_empty() {
                Vec::new()
            } else {
                cache.offline_tracks(&missing_urns)
            };
            let forge = cache.transcode_status();
            (inventory, offline, liked, kept, resolved, forge)
        })
        .await;

        let Ok((inventory, offline, liked, kept, resolved, forge)) = loaded else {
            update_and_publish(self, app, true, |d| {
                if !d.mounted {
                    return false;
                }
                d.loading = false;
                d.error = Some(OfflineErrorCode::InventoryReadFailed);
                true
            });
            return;
        };

        update_and_publish(self, app, true, move |d| {
            if !d.mounted {
                return false;
            }
            for track in resolved {
                d.track_by_urn.insert(track.urn.clone(), Arc::new(track));
            }
            if let Some(liked_vec) = liked {
                let mut next_liked = Vec::with_capacity(liked_vec.len());
                for track in liked_vec {
                    let arc = Arc::new(track);
                    d.track_by_urn.insert(arc.urn.clone(), Arc::clone(&arc));
                    next_liked.push(arc);
                }
                d.liked_tracks = next_liked;
            }
            if !d.user_picked_section
                && d.open_scope.is_none()
                && d.section == OfflineSection::Likes
                && d.liked_tracks.is_empty()
                && !inventory.is_empty()
            {
                d.section = if inventory.iter().any(|entry| entry.liked) {
                    OfflineSection::Downloaded
                } else {
                    OfflineSection::Cached
                };
            }
            d.inventory = inventory;
            d.offline = offline;
            d.kept_urns = kept;
            d.forge = forge;
            d.loading = false;
            d.error = None;
            let OfflineData {
                track_by_urn,
                inventory,
                liked_tracks,
                offline,
                ..
            } = d;
            prune_track_cache(track_by_urn, inventory, liked_tracks, offline);
            true
        });
    }

    pub(crate) fn unmount(&self) {
        let slices_guard = self.slices.lock().unwrap_or_else(PoisonError::into_inner);
        let mut d = self.data.lock().unwrap_or_else(PoisonError::into_inner);
        d.release_loaded();
        if let Some(slices) = slices_guard.as_ref() {
            for id in slices.tracks.ids() {
                slices.tracks.remove(&id);
            }
            slices.list.set_if_changed(OfflineTrackListView {
                section: d.section,
                open_scope: d.open_scope.clone(),
                likes_section: d.section == OfflineSection::Likes,
                ..OfflineTrackListView::default()
            });
        }
    }

    pub(crate) fn publish_all(&self, app: &App, sync_tracks_family: bool) {
        publish_state(self, app, sync_tracks_family);
    }

    pub(crate) fn publish_view_only(&self, app: &App) {
        publish_state(self, app, false);
    }

    pub(crate) fn publish_view_if_mounted(&self, app: &App) {
        publish_if_mounted(self, app, false);
    }
}
