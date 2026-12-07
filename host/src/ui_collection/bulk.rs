use std::collections::HashSet;

use sc_app::{App, Store};
use sc_cache::{Ask, Cache, CollectionKind, CollectionMeta, Entry, PlaybackQuality};
use sc_model::Track;
use sc_rpc::RpcError;
use serde_json::Value;

use crate::ui_shell::{ToastTone, push_toast};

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

fn busy_toast_key(busy: &str) -> &'static str {
    let scope = busy.strip_prefix("busy:").unwrap_or(busy);
    match scope.split(':').next().unwrap_or("") {
        "likes" => "cache.bulk_busy_likes",
        "playlist" => "cache.bulk_busy_playlist",
        "album" => "cache.bulk_busy_album",
        _ => "cache.bulk_busy",
    }
}

#[allow(clippy::too_many_arguments)]
pub fn start_bulk_cache(
    app: &App,
    scope: &str,
    kind: CollectionKind,
    title: &str,
    author: &str,
    artwork_url: Option<String>,
    urns: &[String],
) -> Result<usize, RpcError> {
    let cache = app.state::<Cache>();
    let store = app.store();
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
        push_toast(app, ToastTone::Info, "cache.bulk_empty", None);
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
    if let Err(busy) = cache.begin_bulk_cache(scope.to_owned(), count as u32) {
        push_toast(app, ToastTone::Bad, busy_toast_key(&busy), None);
        return Err(RpcError::new("busy", busy));
    }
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
