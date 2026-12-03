use std::collections::HashSet;

use sc_app::Store;
use sc_cache::{Ask, Cache, CollectionKind, CollectionMeta, Entry, PlaybackQuality};
use sc_model::Track;
use sc_rpc::RpcError;
use serde_json::Value;

use super::types::CollectionSaveView;

const FALLBACK_TRACK_MS: u64 = 210_000;
const BYTES_PER_SEC: u64 = 32_000;

pub fn estimate_bytes(durations_ms: &[u64], total: usize) -> u64 {
    if total == 0 {
        return 0;
    }
    let known: u64 = durations_ms.iter().copied().sum();
    let avg = if !durations_ms.is_empty() && known > 0 {
        known / durations_ms.len() as u64
    } else {
        FALLBACK_TRACK_MS
    };
    let missing = total.saturating_sub(durations_ms.len()) as u64;
    let total_ms = known + missing * avg;
    (total_ms / 1000) * BYTES_PER_SEC
}

#[allow(clippy::too_many_arguments)]
pub fn build_save_view(
    store: &Store,
    cache: &Cache,
    scope: &str,
    title: &str,
    urns: &[String],
    total: usize,
    durations_ms: &[u64],
    mp3_supported: bool,
) -> CollectionSaveView {
    let mut seen = HashSet::new();
    let mut saved = 0usize;
    for urn in urns {
        if seen.insert(urn.as_str()) && cache.is_pinned(urn) {
            saved += 1;
        }
    }
    let bulk_active = store
        .get(sc_cache::BULK_KEY)
        .and_then(|s| s.value.get("active").cloned())
        .filter(|v| !v.is_null());
    let bulk_scope = bulk_active
        .as_ref()
        .and_then(|v| v.get("scope").and_then(Value::as_str));
    let caching = bulk_scope == Some(scope);
    let cache_busy = bulk_active.is_some();
    let (cache_done, cache_total, cache_failed) = if caching {
        let b = bulk_active.as_ref();
        (
            b.and_then(|v| v.get("done").and_then(Value::as_u64))
                .unwrap_or(0) as usize,
            b.and_then(|v| v.get("total").and_then(Value::as_u64))
                .unwrap_or(0) as usize,
            b.and_then(|v| v.get("failed").and_then(Value::as_u64))
                .unwrap_or(0) as usize,
        )
    } else {
        (0, 0, 0)
    };
    let export_val = store
        .get(sc_library::EXPORT_KEY)
        .map(|s| (*s.value).clone())
        .filter(|v| !v.is_null());
    let export_status = export_val
        .as_ref()
        .and_then(|v| v.get("status").and_then(Value::as_str));
    let export_running = matches!(export_status, Some("preparing" | "running"));
    let export_scope = export_val
        .as_ref()
        .and_then(|v| v.get("scope").and_then(Value::as_str));
    let export_active = export_running && export_scope == Some(scope);
    let (export_cancelling, export_preparing, export_done, export_total, export_failed) =
        if export_active {
            let e = export_val.as_ref();
            (
                e.and_then(|v| v.get("cancelling").and_then(Value::as_bool))
                    .unwrap_or(false),
                export_status == Some("preparing"),
                e.and_then(|v| v.get("done").and_then(Value::as_u64))
                    .unwrap_or(0) as usize,
                e.and_then(|v| v.get("total").and_then(Value::as_u64))
                    .unwrap_or(0) as usize,
                e.and_then(|v| v.get("failed").and_then(Value::as_u64))
                    .unwrap_or(0) as usize,
            )
        } else {
            (false, false, 0, 0, 0)
        };
    let count = total.max(urns.len());
    CollectionSaveView {
        scope: scope.to_owned(),
        title: title.to_owned(),
        total: count,
        saved,
        estimated_bytes: estimate_bytes(durations_ms, count),
        caching,
        cache_busy,
        cache_done,
        cache_total,
        cache_failed,
        export_active,
        export_busy: export_running,
        export_cancelling,
        export_preparing,
        export_done,
        export_total,
        export_failed,
        mp3_supported,
    }
}

pub fn has_offline_copy(store: &Store, scope: &str) -> bool {
    store
        .get(sc_cache::OFFLINE_KEY)
        .and_then(|s| {
            s.value
                .get("collections")
                .and_then(Value::as_array)
                .cloned()
        })
        .is_some_and(|list| {
            list.iter()
                .any(|item| item.get("scope").and_then(Value::as_str) == Some(scope))
        })
}

#[allow(clippy::too_many_arguments)]
pub fn start_bulk_cache(
    cache: &Cache,
    store: &Store,
    scope: &str,
    kind: CollectionKind,
    title: &str,
    author: &str,
    artwork_url: Option<String>,
    urns: &[String],
) -> Result<usize, RpcError> {
    let mut seen = HashSet::new();
    let mut tracks = Vec::new();
    let mut entries = Vec::new();
    for urn in urns {
        if !seen.insert(urn.as_str()) {
            continue;
        }
        let Some(slice) = store.get(&format!("track:{urn}")) else {
            continue;
        };
        let Ok(track) = serde_json::from_value::<Track>((*slice.value).clone()) else {
            continue;
        };
        if track.is_locked() {
            continue;
        }
        let storage_quality = track
            .scd_meta
            .as_ref()
            .and_then(|m| m.storage_quality)
            .and_then(|q| serde_json::to_value(q).ok())
            .and_then(|v| v.as_str().and_then(PlaybackQuality::parse));
        entries.push(Entry {
            urn: track.urn.clone(),
            ask: Ask {
                duration_ms: Some(u64::from(track.full_duration.unwrap_or(track.duration))),
                storage_quality,
                quality: None,
            },
        });
        tracks.push(track);
    }
    if entries.is_empty() {
        return Ok(0);
    }
    let meta = CollectionMeta {
        kind,
        title: title.to_owned(),
        author: author.to_owned(),
        artwork_url,
    };
    cache.offline_remember_collection(scope, meta, tracks);
    let count = entries.len();
    cache
        .begin_bulk_cache(scope.to_owned(), count as u32)
        .map_err(|busy| RpcError::new("busy", busy))?;
    let bg = cache.clone();
    tokio::spawn(async move {
        bg.run_bulk_cache(entries).await;
    });
    Ok(count)
}

pub fn preload_hover_track(cache: &Cache, store: &Store, urn: &str) {
    if !cache.hover_preload() {
        return;
    }
    let Some(slice) = store.get(&format!("track:{urn}")) else {
        return;
    };
    let duration_ms = slice
        .value
        .get("full_duration")
        .or_else(|| slice.value.get("duration"))
        .and_then(Value::as_u64);
    cache.preload(vec![Entry {
        urn: urn.to_owned(),
        ask: Ask {
            duration_ms,
            storage_quality: None,
            quality: None,
        },
    }]);
}
