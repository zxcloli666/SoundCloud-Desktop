mod snapshot;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use sc_api::Api;
use sc_app::{App, Builder};
use sc_library::{Library, OWNED_KEY, SYNC_KEY};
use sc_link::{Link, MOBILE_KEY};
use sc_player::{Player, TasteKind};
use scd_mobile_sync::{
    ApiBackend, Config, Controller, Keys, Limits, NoopWebView, SerialStore, WebViewPort,
};
use serde_json::Value;
use tokio::sync::Notify;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;
use tokio::time::Sleep;

use crate::ui_gate::{Batch, run_projection};

use self::snapshot::{build_snapshot, owned_epoch_bumped, read_owned_epoch};

const SERIAL_FILE: &str = "mobile-sync.json";
const WRITE_DEBOUNCE: Duration = Duration::from_millis(1_000);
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

pub(super) enum Trigger {
    Slice,
    Refresh,
    Like,
    OwnedWrite,
}

pub(crate) fn bind(app: &App, reg: Registered) -> AbortHandle {
    let store = app.store().clone();
    let drawing = app.watch_drawing();
    let controller = app.state::<Controller>().clone();
    let link = app.state::<Link>().clone();
    let library = app.state::<Library>().clone();
    let mut taste = app.state::<Player>().taste_notes();
    let mut token = app.state::<sc_auth::Auth>().token();
    let api = reg.api;
    let has_keys = reg.has_keys;
    let refresh = reg.refresh;
    let (tx, mut rx) = tokio::sync::mpsc::channel::<()>(2);
    let owned_write = Arc::new(Notify::new());

    let trigger_tx = tx;
    let visible = drawing.clone();
    let owned_tx = Arc::clone(&owned_write);
    let proj_store = store.clone();
    let mut seen_owned_epoch = read_owned_epoch(&proj_store);
    let proj_handle = app.runtime().spawn(async move {
        run_projection(proj_store.clone(), drawing, move |batch| {
            let (sync_or_mobile, owned_changed) = match batch {
                Batch::All => (true, true),
                Batch::Keys(keys) => (
                    keys.iter().any(|key| {
                        key == SYNC_KEY || key == MOBILE_KEY || key == sc_auth::SLICE_KEY
                    }),
                    keys.iter().any(|key| key == OWNED_KEY),
                ),
            };
            if owned_changed {
                let now_epoch = read_owned_epoch(&proj_store);
                let bumped = owned_epoch_bumped(seen_owned_epoch, now_epoch);
                seen_owned_epoch = now_epoch;
                if bumped {
                    owned_tx.notify_one();
                }
            }
            if sync_or_mobile {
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
            loop {
                let active = async {
                    let mut last_key: Option<(bool, u32, Value)> = None;
                    let mut write_timer: Option<Pin<Box<Sleep>>> = None;
                    let mut pending_like = false;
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
                            _ = owned_write.notified() => {
                                write_timer = Some(Box::pin(tokio::time::sleep(WRITE_DEBOUNCE)));
                                continue;
                            }
                            note = taste.recv(), if taste_open => {
                                match note {
                                    Ok(n) if n.kind == TasteKind::Like => {
                                        pending_like = true;
                                        write_timer = Some(Box::pin(tokio::time::sleep(WRITE_DEBOUNCE)));
                                    }
                                    Ok(_) => {}
                                    Err(RecvError::Lagged(_)) => {
                                        pending_like = true;
                                        write_timer = Some(Box::pin(tokio::time::sleep(WRITE_DEBOUNCE)));
                                    }
                                    Err(RecvError::Closed) => {
                                        taste_open = false;
                                    }
                                }
                                continue;
                            }
                            () = sleep_opt(&mut write_timer), if write_timer.is_some() => {
                                write_timer = None;
                                last_key = None;
                                if std::mem::take(&mut pending_like) {
                                    Trigger::Like
                                } else {
                                    Trigger::OwnedWrite
                                }
                            }
                        };
                        let Some(session) = api.session() else {
                            last_key = None;
                            pending_like = false;
                            write_timer = None;
                            continue;
                        };
                        let Some(snapshot) = build_snapshot(&store, &api, &link, trigger).await else {
                            continue;
                        };
                        if api
                            .session()
                            .is_none_or(|current| current.token != session.token)
                        {
                            last_key = None;
                            continue;
                        }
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
                };
                tokio::select! {
                    biased;
                    changed = token.changed() => {
                        if changed.is_err() { return; }
                    }
                    _ = active => return,
                }
                taste = taste.resubscribe();
                controller.reset_session().await;
                if token.borrow().is_some() && *visible.borrow() {
                    refresh.notify_one();
                }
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
