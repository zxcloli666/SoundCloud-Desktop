use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use sc_app::Family;
use sc_cache::{CacheInventoryEntry, Stage};

use super::build::{OfflineEntry, build_collection_entries, build_track_item};
use super::controller::OfflineData;
use super::types::OfflineTrackItem;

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
    likes_entries: Vec<OfflineEntry>,
    cached_entries: Vec<OfflineEntry>,
    inv_by_urn: &HashMap<&str, &CacheInventoryEntry>,
) {
    let forging: HashSet<&str> = d
        .forge
        .transcoding_urns
        .iter()
        .map(String::as_str)
        .collect();
    let mut all_entries: HashMap<String, OfflineEntry> =
        HashMap::with_capacity(likes_entries.len() + cached_entries.len());
    for entry in cached_entries.into_iter().chain(likes_entries) {
        all_entries.entry(entry.urn.clone()).or_insert(entry);
    }
    for col in &d.offline.collections {
        for entry in build_collection_entries(col, &d.track_by_urn, inv_by_urn) {
            all_entries.entry(entry.urn.clone()).or_insert(entry);
        }
    }
    stamps.retain(|urn, _| {
        if all_entries.contains_key(urn) {
            true
        } else {
            tracks.remove(urn);
            false
        }
    });
    for (urn, entry) in all_entries {
        let is_forging = forging.contains(urn.as_str());
        let stamp = TrackSyncStamp::of(&entry, is_forging);
        if stamps.get(&urn) == Some(&stamp) {
            continue;
        }
        let item = build_track_item(&entry, is_forging);
        let same = tracks.read(&urn, |cur| *cur == item).unwrap_or(false);
        if !same {
            tracks.set(&urn, item);
        }
        stamps.insert(urn, stamp);
    }
}
