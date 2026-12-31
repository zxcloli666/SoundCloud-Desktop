use std::collections::{HashMap, HashSet};
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use sc_app::{App, Change};
use sc_cache::Cache;
use serde_json::{Value, json};
use tokio::time::Sleep;

use crate::jni_bridge::JniBridge;

const DOWNLOAD_PREFIX: &str = "download:";
const SAVED_KEY: &str = "cache.saved";
const FINISH_DELAY: Duration = Duration::from_millis(300);

fn read_saved(snapshot: &[sc_rpc::SliceMsg], out: &mut HashSet<String>) {
    out.clear();
    for slice in snapshot {
        if slice.key.as_ref() == SAVED_KEY
            && let Some(urns) = slice.value.get("urns").and_then(Value::as_array)
        {
            for urn in urns {
                if let Some(urn) = urn.as_str() {
                    out.insert(urn.to_owned());
                }
            }
        }
    }
}

fn clear_tracked(tracked: &mut HashSet<String>) {
    for urn in tracked.drain() {
        scd_host::clear_offline_download_intent(&urn);
    }
}

pub(crate) fn start(app: App, bridge: Arc<JniBridge>) {
    let store = app.store().clone();
    let runtime = app.runtime().clone();
    runtime.spawn(async move {
        let mut rx = store.bus().subscribe();
        let mut tracked: HashSet<String> = HashSet::new();
        let mut active: HashMap<String, (f64, bool)> = HashMap::new();
        let mut saved: HashSet<String> = HashSet::new();
        read_saved(&store.snapshot(&[SAVED_KEY.to_owned()]).slices, &mut saved);
        let mut was_active = false;
        let mut last_payload = String::new();
        let mut finish_timer: Option<Pin<Box<Sleep>>> = None;
        sync_media_store(&app, &bridge);
        loop {
            let change = if let Some(timer) = finish_timer.as_mut() {
                tokio::select! {
                    biased;
                    result = rx.recv() => Some(result),
                    _ = timer.as_mut() => None,
                }
            } else {
                Some(rx.recv().await)
            };
            let change = match change {
                Some(change) => change,
                None => {
                    finish_timer = None;
                    read_saved(&store.snapshot(&[SAVED_KEY.to_owned()]).slices, &mut saved);
                    let done = tracked.iter().filter(|urn| saved.contains(*urn)).count();
                    clear_tracked(&mut tracked);
                    let payload = json!({ "kind": "done", "count": done }).to_string();
                    let _ = bridge.download_status(&payload);
                    last_payload.clear();
                    was_active = false;
                    continue;
                }
            };
            let change = match change {
                Ok(change) => change,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                    finish_timer = None;
                    active.clear();
                    was_active = false;
                    last_payload.clear();
                    clear_tracked(&mut tracked);
                    read_saved(&store.snapshot(&[SAVED_KEY.to_owned()]).slices, &mut saved);
                    continue;
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                    clear_tracked(&mut tracked);
                    return;
                }
            };
            let slice = match change {
                Change::Slice(slice) => slice,
                Change::Event(_) => continue,
            };
            let key = slice.key.as_ref();
            let mut saved_changed = false;
            if key == SAVED_KEY {
                if let Some(urns) = slice.value.get("urns").and_then(Value::as_array) {
                    saved.clear();
                    for urn in urns {
                        if let Some(urn) = urn.as_str() {
                            saved.insert(urn.to_owned());
                        }
                    }
                    saved_changed = true;
                }
            } else if let Some(urn) = key.strip_prefix(DOWNLOAD_PREFIX) {
                let offline = scd_host::is_offline_download_intent(urn);
                if slice.value.is_null() {
                    if active.remove(urn).is_none() {
                        continue;
                    }
                } else if offline {
                    let progress = slice
                        .value
                        .get("progress")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0)
                        .clamp(0.0, 1.0);
                    let sized = slice
                        .value
                        .get("total")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0)
                        > 0.0;
                    active.insert(urn.to_owned(), (progress, sized));
                    tracked.insert(urn.to_owned());
                } else {
                    continue;
                }
            } else {
                continue;
            }
            if saved_changed {
                sync_media_store(&app, &bridge);
            }
            if !active.is_empty() {
                finish_timer = None;
                was_active = true;
                let count = active.len();
                let total: f64 = active.values().map(|(progress, _)| *progress).sum();
                let percent = ((total / count as f64) * 100.0).round() as u32;
                let indeterminate = active.values().all(|(_, sized)| !*sized);
                let payload = json!({
                    "kind": "progress",
                    "count": count,
                    "percent": percent.clamp(0, 100),
                    "indeterminate": indeterminate,
                })
                .to_string();
                if payload != last_payload {
                    last_payload = payload.clone();
                    let _ = bridge.download_status(&payload);
                }
            } else if was_active && finish_timer.is_none() {
                finish_timer = Some(Box::pin(tokio::time::sleep(FINISH_DELAY)));
            }
        }
    });
}

fn sync_media_store(app: &App, bridge: &JniBridge) {
    let store = app.store();
    let cache = app.state::<Cache>();
    let mut tracks = Vec::new();
    if let Some(saved) = store.get(SAVED_KEY)
        && let Some(urns) = saved.value.get("urns").and_then(Value::as_array)
    {
        for urn in urns {
            let Some(urn) = urn.as_str() else {
                continue;
            };
            let Some(path) = cache.get_cache_path(urn) else {
                continue;
            };
            let track = store
                .get(&format!("track:{urn}"))
                .map(|slice| (*slice.value).clone())
                .unwrap_or(Value::Null);
            let title = track
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let artist = track
                .pointer("/user/username")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let duration_ms = track
                .get("full_duration")
                .or_else(|| track.get("duration"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            tracks.push(json!({
                "urn": urn,
                "path": path,
                "title": title,
                "artist": artist,
                "durationMs": duration_ms,
            }));
        }
    }
    let payload = json!({ "tracks": tracks }).to_string();
    let _ = bridge.media_store_sync(&payload);
}
