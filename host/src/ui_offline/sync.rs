use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use sc_app::Family;
use sc_cache::{CacheInventoryEntry, OfflineView, Stage};
use sc_model::Track;

use super::build::{OfflineEntry, build_track_item};
use super::controller::OfflineData;
use super::types::OfflineTrackItem;

pub(crate) const MAX_TRACK_CACHE_BYTES: usize = 8 * 1024 * 1024;

impl OfflineData {
    pub(crate) fn release_loaded(&mut self) {
        self.mounted = false;
        self.loading = true;
        self.error = None;
        self.inventory = Vec::new();
        self.liked_tracks = Vec::new();
        self.track_by_urn = HashMap::new();
        self.kept_urns = HashSet::new();
        self.offline = OfflineView::default();
        self.playable_tracks = Vec::new();
        self.sync_stamps = HashMap::new();
    }
}

pub(crate) fn estimate_track_bytes(track: &Track) -> usize {
    let opt = |s: &Option<String>| s.as_ref().map_or(0, String::len);
    std::mem::size_of::<Track>()
        + track.urn.len()
        + track.title.len()
        + opt(&track.artwork_url)
        + opt(&track.permalink_url)
        + opt(&track.waveform_url)
        + opt(&track.genre)
        + opt(&track.tag_list)
        + opt(&track.description)
        + opt(&track.language)
        + opt(&track.release_date)
        + opt(&track.created_at)
        + opt(&track.last_modified)
        + opt(&track.policy)
        + track.user.urn.len()
        + track.user.username.len()
        + opt(&track.user.avatar_url)
}

pub(crate) fn prune_track_cache(
    track_by_urn: &mut HashMap<String, Arc<Track>>,
    inventory: &[CacheInventoryEntry],
    liked: &[Arc<Track>],
    offline: &OfflineView,
) {
    let mut live: HashSet<&str> = HashSet::with_capacity(inventory.len() + liked.len());
    for entry in inventory {
        live.insert(entry.urn.as_str());
    }
    for track in liked {
        live.insert(track.urn.as_str());
    }
    for col in &offline.collections {
        for urn in &col.track_urns {
            live.insert(urn.as_str());
        }
    }
    track_by_urn.retain(|urn, _| live.contains(urn.as_str()));

    let mut total: usize = track_by_urn
        .iter()
        .map(|(k, v)| k.len() + estimate_track_bytes(v))
        .sum();
    if total <= MAX_TRACK_CACHE_BYTES {
        return;
    }
    let priority: HashSet<&str> = inventory.iter().map(|e| e.urn.as_str()).collect();
    let mut evictable: Vec<(String, usize, bool)> = track_by_urn
        .iter()
        .map(|(k, v)| {
            (
                k.clone(),
                k.len() + estimate_track_bytes(v),
                priority.contains(k.as_str()),
            )
        })
        .collect();
    evictable.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| b.1.cmp(&a.1)));
    for (urn, bytes, _) in evictable {
        if total <= MAX_TRACK_CACHE_BYTES {
            break;
        }
        if track_by_urn.remove(&urn).is_some() {
            total = total.saturating_sub(bytes);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct TrackSyncStamp {
    track_ptr: usize,
    cached: bool,
    liked: bool,
    stage: Option<Stage>,
    forging: bool,
    bytes: u64,
    duration_ms: Option<u64>,
    expected_duration_ms: Option<u64>,
    stub: bool,
}

impl TrackSyncStamp {
    fn of(entry: &OfflineEntry, forging: bool) -> Self {
        Self {
            track_ptr: Arc::as_ptr(&entry.track) as usize,
            cached: entry.inv.is_some(),
            liked: entry.inv.as_ref().is_some_and(|i| i.liked),
            stage: entry.inv.as_ref().map(|i| i.stage),
            forging,
            bytes: entry.inv.as_ref().map_or(0, |i| i.bytes),
            duration_ms: entry.inv.as_ref().and_then(|i| i.duration_ms),
            expected_duration_ms: entry.inv.as_ref().and_then(|i| i.expected_duration_ms),
            stub: entry.stub,
        }
    }
}

pub(crate) fn sync_track_family(
    tracks: &Family<OfflineTrackItem>,
    d: &OfflineData,
    stamps: &mut HashMap<String, TrackSyncStamp>,
    active_entries: &[OfflineEntry],
) {
    let forging: HashSet<&str> = d
        .forge
        .transcoding_urns
        .iter()
        .map(String::as_str)
        .collect();
    let mut all_entries: HashMap<&str, &OfflineEntry> =
        HashMap::with_capacity(active_entries.len());
    for entry in active_entries {
        all_entries.entry(entry.urn.as_str()).or_insert(entry);
    }
    stamps.retain(|urn, _| {
        if all_entries.contains_key(urn.as_str()) {
            true
        } else {
            tracks.remove(urn);
            false
        }
    });
    for (urn, entry) in all_entries {
        let is_forging = forging.contains(urn);
        let stamp = TrackSyncStamp::of(entry, is_forging);
        if stamps.get(urn) == Some(&stamp) {
            continue;
        }
        let item = build_track_item(entry, is_forging);
        let same = tracks.read(urn, |cur| *cur == item).unwrap_or(false);
        if !same {
            tracks.set(urn, item);
        }
        stamps.insert(urn.to_owned(), stamp);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Arc;

    use sc_cache::{CacheInventoryEntry, OfflineView, Stage};
    use sc_model::Track;
    use serde_json::json;

    use super::{MAX_TRACK_CACHE_BYTES, estimate_track_bytes, prune_track_cache};

    fn make_track(id: i64, desc_len: usize) -> Arc<Track> {
        Arc::new(
            serde_json::from_value(json!({
                "id": id,
                "urn": format!("soundcloud:tracks:{id}"),
                "title": format!("Track {id}"),
                "duration": 180_000,
                "description": "x".repeat(desc_len),
                "user": {
                    "id": id + 1000,
                    "urn": format!("soundcloud:users:{}", id + 1000),
                    "username": "Artist"
                }
            }))
            .unwrap(),
        )
    }

    fn inv_entry(id: i64) -> CacheInventoryEntry {
        CacheInventoryEntry {
            urn: format!("soundcloud:tracks:{id}"),
            liked: false,
            stage: Stage::Clean,
            bytes: 1024,
            duration_ms: Some(180_000),
            expected_duration_ms: Some(180_000),
            quality: None,
            source: None,
            modified_at: None,
        }
    }

    #[test]
    fn prune_track_cache_drops_unreferenced_and_enforces_budget() {
        let mut cache: HashMap<String, Arc<Track>> = HashMap::new();
        let kept = make_track(1, 32);
        let stale = make_track(2, 32);
        cache.insert(kept.urn.clone(), Arc::clone(&kept));
        cache.insert(stale.urn.clone(), stale);

        prune_track_cache(&mut cache, &[inv_entry(1)], &[], &OfflineView::default());
        assert!(cache.contains_key("soundcloud:tracks:1"));
        assert!(!cache.contains_key("soundcloud:tracks:2"));

        let mut liked = Vec::new();
        let chunk = 128 * 1024;
        let count = (MAX_TRACK_CACHE_BYTES / chunk) + 12;
        for idx in 10..(10 + count as i64) {
            let track = make_track(idx, chunk);
            cache.insert(track.urn.clone(), Arc::clone(&track));
            liked.push(track);
        }
        prune_track_cache(&mut cache, &[inv_entry(1)], &liked, &OfflineView::default());
        let used: usize = cache
            .iter()
            .map(|(k, v)| k.len() + estimate_track_bytes(v))
            .sum();
        assert!(used <= MAX_TRACK_CACHE_BYTES);
        assert!(cache.contains_key("soundcloud:tracks:1"));
        assert!(cache.len() < count);
    }
}
