use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use sc_cache::{CacheInventoryEntry, OfflineCollection, TranscodeStatus};
use sc_library::rating_of;
use sc_model::Track;
use sc_model::display::track_display;
use serde_json::json;

use super::types::{OfflineCollectionItem, OfflineForgeView, OfflineTrackItem};

const DURATION_TOLERANCE_MS: u64 = 4_000;
const DURATION_TOLERANCE_FRAC: f64 = 0.04;

#[derive(Clone)]
pub struct OfflineEntry {
    pub urn: String,
    pub track: Arc<Track>,
    pub inv: Option<CacheInventoryEntry>,
    pub stub: bool,
}

pub fn is_truncated(inv: Option<&CacheInventoryEntry>) -> bool {
    let Some(inv) = inv else {
        return false;
    };
    let (Some(actual), Some(expected)) = (inv.duration_ms, inv.expected_duration_ms) else {
        return false;
    };
    if actual == 0 || expected == 0 {
        return false;
    }
    let tol = ((expected as f64) * DURATION_TOLERANCE_FRAC).round() as u64;
    let tol = tol.max(DURATION_TOLERANCE_MS);
    actual.saturating_add(tol) < expected
}

pub fn effective_duration_ms(entry: &OfflineEntry) -> u64 {
    entry
        .inv
        .as_ref()
        .and_then(|inv| inv.duration_ms)
        .unwrap_or_else(|| u64::from(entry.track.full_duration.unwrap_or(entry.track.duration)))
}

pub fn bytes_of(entry: &OfflineEntry) -> u64 {
    entry.inv.as_ref().map_or(0, |i| i.bytes)
}

pub fn urn_id(urn: &str) -> &str {
    urn.rsplit(':').next().unwrap_or(urn)
}

pub fn stub_track(inv: &CacheInventoryEntry) -> Arc<Track> {
    Arc::new(
        serde_json::from_value(json!({
            "id": 0,
            "urn": inv.urn,
            "title": urn_id(&inv.urn),
            "duration": inv.duration_ms.unwrap_or(0) as u32,
            "user": { "id": 0, "urn": "", "username": "" }
        }))
        .expect("stub track json is valid"),
    )
}

pub fn build_likes_entries(
    liked_tracks: &[Arc<Track>],
    inventory: &[CacheInventoryEntry],
    inv_by_urn: &HashMap<&str, &CacheInventoryEntry>,
    track_by_urn: &HashMap<String, Arc<Track>>,
    kept_urns: &HashSet<String>,
) -> Vec<OfflineEntry> {
    let mut seen = HashSet::with_capacity(liked_tracks.len() + inventory.len());
    let mut out = Vec::with_capacity(liked_tracks.len());
    for track in liked_tracks {
        if !seen.insert(track.urn.as_str()) {
            continue;
        }
        out.push(OfflineEntry {
            urn: track.urn.clone(),
            track: Arc::clone(track),
            inv: inv_by_urn.get(track.urn.as_str()).copied().cloned(),
            stub: false,
        });
    }
    for inv in inventory {
        if !inv.liked || !seen.insert(inv.urn.as_str()) || kept_urns.contains(&inv.urn) {
            continue;
        }
        if let Some(track) = track_by_urn.get(&inv.urn) {
            out.push(OfflineEntry {
                urn: inv.urn.clone(),
                track: Arc::clone(track),
                inv: Some(inv.clone()),
                stub: false,
            });
        } else {
            out.push(OfflineEntry {
                urn: inv.urn.clone(),
                track: stub_track(inv),
                inv: Some(inv.clone()),
                stub: true,
            });
        }
    }
    out
}

pub fn entry_with_inv(
    inv: &CacheInventoryEntry,
    track_by_urn: &HashMap<String, Arc<Track>>,
) -> OfflineEntry {
    match track_by_urn.get(&inv.urn) {
        Some(track) => OfflineEntry {
            urn: inv.urn.clone(),
            track: Arc::clone(track),
            inv: Some(inv.clone()),
            stub: false,
        },
        None => OfflineEntry {
            urn: inv.urn.clone(),
            track: stub_track(inv),
            inv: Some(inv.clone()),
            stub: true,
        },
    }
}

pub fn build_cached_entries(
    inventory: &[CacheInventoryEntry],
    track_by_urn: &HashMap<String, Arc<Track>>,
) -> Vec<OfflineEntry> {
    inventory
        .iter()
        .map(|inv| entry_with_inv(inv, track_by_urn))
        .collect()
}

pub fn build_downloaded_entries(
    pinned_urns: &[String],
    inventory: &[CacheInventoryEntry],
    track_by_urn: &HashMap<String, Arc<Track>>,
) -> Vec<OfflineEntry> {
    let saved: HashMap<&str, &CacheInventoryEntry> = inventory
        .iter()
        .filter(|inv| inv.liked)
        .map(|inv| (inv.urn.as_str(), inv))
        .collect();
    let mut seen: HashSet<&str> = HashSet::with_capacity(saved.len());
    let mut out: Vec<OfflineEntry> = Vec::with_capacity(saved.len());
    for urn in pinned_urns {
        if let Some(inv) = saved.get(urn.as_str())
            && seen.insert(inv.urn.as_str())
        {
            out.push(entry_with_inv(inv, track_by_urn));
        }
    }
    for inv in inventory {
        if inv.liked && seen.insert(inv.urn.as_str()) {
            out.push(entry_with_inv(inv, track_by_urn));
        }
    }
    out
}

pub fn build_collection_views(
    collections: &[OfflineCollection],
    inv_by_urn: &HashMap<&str, &CacheInventoryEntry>,
) -> Vec<OfflineCollectionItem> {
    collections
        .iter()
        .map(|col| {
            let mut saved_count = 0usize;
            let mut bytes = 0u64;
            for urn in &col.track_urns {
                if let Some(inv) = inv_by_urn.get(urn.as_str()) {
                    saved_count += 1;
                    bytes = bytes.saturating_add(inv.bytes);
                }
            }
            OfflineCollectionItem {
                scope: col.scope.clone(),
                kind: col.kind,
                title: col.title.clone(),
                author: col.author.clone(),
                artwork_url: col.artwork_url.clone(),
                total: col.track_urns.len(),
                saved_count,
                bytes,
            }
        })
        .collect()
}

pub fn build_collection_entries(
    collection: &OfflineCollection,
    track_by_urn: &HashMap<String, Arc<Track>>,
    inv_by_urn: &HashMap<&str, &CacheInventoryEntry>,
) -> Vec<OfflineEntry> {
    let mut out = Vec::with_capacity(collection.track_urns.len());
    for urn in &collection.track_urns {
        let inv = inv_by_urn.get(urn.as_str()).copied().cloned();
        if let Some(track) = track_by_urn.get(urn) {
            out.push(OfflineEntry {
                urn: urn.clone(),
                track: Arc::clone(track),
                inv,
                stub: false,
            });
        } else if let Some(inv) = inv {
            out.push(OfflineEntry {
                urn: urn.clone(),
                track: stub_track(&inv),
                inv: Some(inv),
                stub: true,
            });
        }
    }
    out
}

pub fn build_track_item(entry: &OfflineEntry, forging: bool) -> OfflineTrackItem {
    let display = track_display(&entry.track);
    let title = if display.title.is_empty() {
        entry.track.title.clone()
    } else {
        display.title
    };
    let artist = if !display.artist_line.is_empty() {
        display.artist_line
    } else {
        entry.track.user.username.clone()
    };
    let artist_urn = (!entry.track.user.urn.is_empty()).then(|| entry.track.user.urn.clone());
    let artist_route = crate::ui_menu::track_meta::artist_route(&entry.track);
    let artwork_raw = entry
        .track
        .artwork_url
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            entry
                .track
                .user
                .avatar_url
                .as_deref()
                .filter(|s| !s.trim().is_empty())
        })
        .map(str::to_owned);
    let rating = entry.track.scd_meta.as_ref().map(rating_of);
    let has_video = entry
        .track
        .videos
        .as_ref()
        .is_some_and(|list| !list.is_empty());
    OfflineTrackItem {
        urn: entry.urn.clone(),
        title,
        artist,
        artist_urn,
        artist_route,
        artwork_raw,
        rating,
        has_video,
        cached: entry.inv.is_some(),
        liked: entry.inv.as_ref().is_some_and(|i| i.liked),
        stage: entry.inv.as_ref().map(|i| i.stage),
        forging,
        truncated: is_truncated(entry.inv.as_ref()),
        bytes: bytes_of(entry),
        duration_ms: effective_duration_ms(entry),
        stub: entry.stub,
    }
}

pub fn build_forge_view(
    status: &TranscodeStatus,
    track_by_urn: &HashMap<String, Arc<Track>>,
) -> OfflineForgeView {
    let forging_title = status.transcoding_urns.first().map(|urn| {
        let base = track_by_urn
            .get(urn)
            .map(|t| t.title.as_str())
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| urn_id(urn));
        let extra = status.transcoding_urns.len().saturating_sub(1);
        if extra > 0 {
            format!("{base} +{extra}")
        } else {
            base.to_owned()
        }
    });
    OfflineForgeView {
        ffmpeg: status.ffmpeg,
        incoming: status.incoming,
        incoming_bytes: status.incoming_bytes,
        transcoding: status.transcoding,
        transcoding_urns: status.transcoding_urns.clone(),
        forging_title,
        clean: status.clean,
        clean_bytes: status.clean_bytes,
    }
}
