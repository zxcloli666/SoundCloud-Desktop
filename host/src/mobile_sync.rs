use std::collections::BTreeMap;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use sc_api::{Api, Call};
use sc_app::{App, Builder};
use sc_library::{Library, SYNC_KEY};
use sc_link::{Link, MOBILE_KEY};
use sc_player::{Player, TasteKind};
use scd_mobile_sync::{
    ApiBackend, Config, Controller, Keys, Limits, NoopWebView, SerialStore, SyncSnapshot,
    WebViewPort,
};
use serde::Deserialize;
use serde_json::{Map, Value};
use tokio::sync::Notify;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;
use tokio::time::Sleep;

use crate::ui_gate::{Batch, run_projection};

const SERIAL_FILE: &str = "mobile-sync.json";
const LIKE_DEBOUNCE: Duration = Duration::from_millis(1_000);
const FINISH_SETTLE: Duration = Duration::from_millis(250);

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

enum Trigger {
    Slice,
    Refresh,
    Like,
}

pub(crate) fn bind(app: &App, reg: Registered) -> AbortHandle {
    let store = app.store().clone();
    let drawing = app.watch_drawing();
    let controller = app.state::<Controller>().clone();
    let link = app.state::<Link>().clone();
    let library = app.state::<Library>().clone();
    let mut taste = app.state::<Player>().taste_notes();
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
            let mut like_timer: Option<Pin<Box<Sleep>>> = None;
            let mut taste_open = true;
            loop {
                let trigger = tokio::select! {
                    msg = rx.recv() => {
                        if msg.is_none() {
                            return;
                        }
                        Trigger::Slice
                    }
                    _ = refresh.notified() => {
                        tokio::time::sleep(FINISH_SETTLE).await;
                        library.refresh_sync();
                        last_key = None;
                        Trigger::Refresh
                    }
                    note = taste.recv(), if taste_open => {
                        match note {
                            Ok(n) if n.kind == TasteKind::Like => {
                                like_timer = Some(Box::pin(tokio::time::sleep(LIKE_DEBOUNCE)));
                            }
                            Ok(_) => {}
                            Err(RecvError::Lagged(_)) => {
                                like_timer = Some(Box::pin(tokio::time::sleep(LIKE_DEBOUNCE)));
                            }
                            Err(RecvError::Closed) => {
                                taste_open = false;
                            }
                        }
                        continue;
                    }
                    () = sleep_opt(&mut like_timer), if like_timer.is_some() => {
                        like_timer = None;
                        last_key = None;
                        Trigger::Like
                    }
                };
                let Some(snapshot) = build_snapshot(&store, &api, &link, trigger).await else {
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

async fn sleep_opt(timer: &mut Option<Pin<Box<Sleep>>>) {
    if let Some(sleep) = timer.as_mut() {
        sleep.as_mut().await;
    }
}

struct AbortOnDrop(AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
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

async fn ensure_mobile_linked(link: &Link, api: &Api) -> bool {
    let view = link.mobile().view();
    if !view.loaded && api.session().is_some() {
        link.mobile().refresh(false).await;
    }
    let view = link.mobile().view();
    view.linked && !view.relink_required
}

async fn build_snapshot(
    store: &sc_app::Store,
    api: &Api,
    link: &Link,
    trigger: Trigger,
) -> Option<SyncSnapshot> {
    let force_fetch = !matches!(trigger, Trigger::Slice);
    let is_like = matches!(trigger, Trigger::Like);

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

    let mobile_linked = if force_fetch || pending_total > 0 {
        ensure_mobile_linked(link, api).await
    } else {
        let view = link.mobile().view();
        view.linked && !view.relink_required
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

    let (mut total, mut by_action) = match api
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

    if is_like
        && by_action
            .get("like_track")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            == 0
    {
        total = total.max(1);
        let mut map = by_action.as_object().cloned().unwrap_or_default();
        map.insert("like_track".to_owned(), Value::from(1));
        by_action = Value::Object(map);
    }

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
