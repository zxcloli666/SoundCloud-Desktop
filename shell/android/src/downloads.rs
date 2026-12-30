use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use sc_app::{App, Change};
use serde_json::{json, Value};

use crate::jni_bridge::JniBridge;

const DOWNLOAD_PREFIX: &str = "download:";
const SAVED_KEY: &str = "cache.saved";

fn read_saved(snapshot: &[sc_rpc::SliceMsg], out: &mut HashSet<String>) {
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

pub(crate) fn start(app: App, bridge: Arc<JniBridge>) {
    let store = app.store().clone();
    app.runtime().spawn(async move {
        let mut rx = store.bus().subscribe();
        let mut tracked: HashSet<String> = HashSet::new();
        let mut active: HashMap<String, (f64, bool)> = HashMap::new();
        let mut saved: HashSet<String> = HashSet::new();
        read_saved(&store.snapshot(&[SAVED_KEY.to_owned()]).slices, &mut saved);
        let mut was_active = false;
        let mut last_payload = String::new();
        loop {
            let change = match rx.recv().await {
                Ok(change) => change,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                    active.clear();
                    was_active = false;
                    continue;
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => return,
            };
            let slice = match change {
                Change::Slice(slice) => slice,
                Change::Event(_) => continue,
            };
            let key = slice.key.as_ref();
            if key == SAVED_KEY {
                if let Some(urns) = slice.value.get("urns").and_then(Value::as_array) {
                    for urn in urns {
                        if let Some(urn) = urn.as_str() {
                            saved.insert(urn.to_owned());
                        }
                    }
                }
            } else if let Some(urn) = key.strip_prefix(DOWNLOAD_PREFIX) {
                if slice.value.is_null() {
                    active.remove(urn);
                } else {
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
                }
            } else {
                continue;
            }
            if !active.is_empty() {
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
            } else if was_active {
                was_active = false;
                // Give cache.saved a moment to include the just-finished track(s).
                tokio::time::sleep(Duration::from_millis(300)).await;
                read_saved(&store.snapshot(&[SAVED_KEY.to_owned()]).slices, &mut saved);
                let done = tracked.iter().filter(|urn| saved.contains(*urn)).count();
                tracked.clear();
                let payload = json!({ "kind": "done", "count": done }).to_string();
                last_payload = payload.clone();
                let _ = bridge.download_status(&payload);
                last_payload.clear();
            }
        }
    });
}
