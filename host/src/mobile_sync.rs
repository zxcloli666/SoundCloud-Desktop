use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use sc_api::{Api, Call};
use sc_app::{App, Builder};
use sc_library::SYNC_KEY;
use sc_link::MOBILE_KEY;
use scd_mobile_sync::{
    ApiBackend, Config, Controller, Keys, Limits, NoopWebView, SerialStore, SyncSnapshot,
    WebViewPort,
};
use serde::Deserialize;
use serde_json::{Map, Value};
use tokio::sync::Notify;
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};

const SERIAL_FILE: &str = "mobile-sync.json";

#[derive(Clone, Default)]
pub struct MobileSyncSetup {
    pub keys: String,
    pub window: Option<Arc<dyn WebViewPort>>,
}

pub struct Wiring {
    pub setup: MobileSyncSetup,
    pub api: Api,
    pub data_dir: PathBuf,
    pub locale: String,
}

pub(crate) struct Registered {
    pub api: Api,
    pub has_keys: bool,
    pub refresh: Arc<Notify>,
}

pub(crate) fn register(app: &mut Builder, wiring: Wiring) -> Registered {
    let keys = Keys::parse(&wiring.setup.keys);
    let has_keys = !keys.is_empty();
    let refresh = Arc::new(Notify::new());
    let notify_on_finish = Arc::clone(&refresh);
    let config = Config {
        app_version: app.config().version.clone(),
        locale: wiring.locale,
        keys,
        serial_store: SerialStore::new(wiring.data_dir.join(SERIAL_FILE)),
        limits: Limits::default(),
        on_finish: Some(Arc::new(move || notify_on_finish.notify_one())),
    };
    let backend = Arc::new(ApiBackend::new(wiring.api.clone()));
    let webview = wiring.setup.window.unwrap_or_else(|| Arc::new(NoopWebView));
    scd_mobile_sync::register(app, config, backend, webview);
    Registered {
        api: wiring.api,
        has_keys,
        refresh,
    }
}

pub(crate) fn bind(app: &App, reg: Registered) -> AbortHandle {
    let store = app.store().clone();
    let drawing = app.watch_drawing();
    let controller = app.state::<Controller>().clone();
    let api = reg.api;
    let has_keys = reg.has_keys;
    let refresh = reg.refresh;
    let (tx, mut rx) = tokio::sync::mpsc::channel::<()>(2);

    let trigger_tx = tx.clone();
    let proj_store = store.clone();
    let proj_handle = app.runtime().spawn(async move {
        run_projection(proj_store, drawing, move |batch| {
            let relevant = match batch {
                Batch::All => true,
                Batch::Keys(keys) => keys.iter().any(|key| key == SYNC_KEY || key == MOBILE_KEY),
            };
            if relevant {
                let _ = trigger_tx.try_send(());
            }
        })
        .await;
    });

    app.runtime()
        .spawn(async move {
            let _proj_guard = AbortOnDrop(proj_handle.abort_handle());
            if !has_keys {
                return;
            }
            let mut last_key: Option<(bool, u32, Value)> = None;
            loop {
                let force_fetch = tokio::select! {
                    msg = rx.recv() => {
                        if msg.is_none() {
                            return;
                        }
                        false
                    }
                    _ = refresh.notified() => {
                        last_key = None;
                        true
                    }
                };
                let Some(snapshot) = build_snapshot(&store, &api, force_fetch).await else {
                    continue;
                };
                let key = (
                    snapshot.mobile_linked,
                    snapshot.pending_total,
                    snapshot.pending_by_action.clone(),
                );
                if last_key.as_ref() == Some(&key) {
                    continue;
                }
                last_key = Some(key);
                controller.evaluate_snapshot(snapshot).await;
            }
        })
        .abort_handle()
}

struct AbortOnDrop(AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MobileViewIn {
    #[serde(default)]
    linked: bool,
    #[serde(default)]
    relink_required: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SyncBucketIn {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    pending_count: u32,
    #[serde(default)]
    failed_count: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SyncStatusIn {
    #[serde(default)]
    pending_count: u32,
    #[serde(default)]
    failed_count: u32,
    #[serde(default)]
    actions: Vec<SyncBucketIn>,
    #[serde(default)]
    pending_by_action: BTreeMap<String, u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SyncViewIn {
    #[serde(default)]
    status: Option<SyncStatusIn>,
}

async fn build_snapshot(
    store: &sc_app::Store,
    api: &Api,
    force_fetch: bool,
) -> Option<SyncSnapshot> {
    let mobile = store
        .get(MOBILE_KEY)
        .and_then(|msg| serde_json::from_value::<MobileViewIn>(msg.value.as_ref().clone()).ok());
    let mobile_linked = mobile
        .as_ref()
        .is_some_and(|m| m.linked && !m.relink_required);

    let sync = store
        .get(SYNC_KEY)
        .and_then(|msg| serde_json::from_value::<SyncViewIn>(msg.value.as_ref().clone()).ok());
    let status = sync.and_then(|s| s.status);
    let (pending_total, inline_by_action, fallback_by_action) = match status.as_ref() {
        Some(s) => {
            let total = s.pending_count.saturating_add(s.failed_count);
            (total, s.pending_by_action.clone(), fallback_actions(s))
        }
        None => (0, BTreeMap::new(), Value::Object(Map::new())),
    };

    if !mobile_linked || (!force_fetch && pending_total == 0) {
        return Some(SyncSnapshot {
            mobile_linked,
            pending_total: 0,
            pending_by_action: Value::Object(Map::new()),
            last_run_at: None,
        });
    }

    if !force_fetch && !inline_by_action.is_empty() {
        let map = inline_by_action
            .into_iter()
            .map(|(k, v)| (k, Value::from(v)))
            .collect();
        return Some(SyncSnapshot {
            mobile_linked,
            pending_total,
            pending_by_action: Value::Object(map),
            last_run_at: None,
        });
    }

    let (total, by_action) = match api
        .call::<SyncStatusIn>(Call::get("/me/sync").quiet())
        .await
    {
        Ok(raw) if !raw.pending_by_action.is_empty() => {
            let map = raw
                .pending_by_action
                .into_iter()
                .map(|(k, v)| (k, Value::from(v)))
                .collect();
            (
                raw.pending_count.saturating_add(raw.failed_count),
                Value::Object(map),
            )
        }
        Ok(raw) => (
            raw.pending_count.saturating_add(raw.failed_count),
            fallback_actions(&raw),
        ),
        Err(_) => (pending_total, fallback_by_action),
    };

    Some(SyncSnapshot {
        mobile_linked,
        pending_total: total,
        pending_by_action: by_action,
        last_run_at: None,
    })
}

fn fallback_actions(status: &SyncStatusIn) -> Value {
    let mut map = Map::new();
    for bucket in &status.actions {
        let count = bucket.pending_count.saturating_add(bucket.failed_count);
        if count > 0 && bucket.kind == "likes" {
            map.insert("like_track".to_owned(), Value::from(count));
        }
    }
    Value::Object(map)
}
