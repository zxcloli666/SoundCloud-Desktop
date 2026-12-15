use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::{App, Builder, Slice};
use sc_rpc::RpcError;
use tokio::runtime::Handle;
use tokio::sync::Mutex;

use crate::backend::BackendPort;
use crate::bundle::{self, Bundle, CONTRACT, Keys, Reject};
use crate::rules::OpenTrigger;
use crate::sandbox::{self, DescribeInput, Limits, RunEnv, RunError};
use crate::serial::SerialStore;
use crate::state::{MOBILE_SYNC_KEY, MobileSyncState, Phase, ProgressUpdate, SyncSnapshot};
use crate::window::WebViewPort;

const BUNDLE_REFRESH_SEC: i64 = 300;

pub type FinishHook = Arc<dyn Fn() + Send + Sync>;

pub struct Config {
    pub app_version: String,
    pub locale: String,
    pub keys: Keys,
    pub serial_store: SerialStore,
    pub limits: Limits,
    pub on_finish: Option<FinishHook>,
}

struct Inner {
    bundle: Option<Bundle>,
    bundle_fetched_at: i64,
    trigger: Option<OpenTrigger>,
    running: bool,
    dismissed_until: i64,
}

#[derive(Clone)]
pub struct Controller {
    config: Arc<Config>,
    backend: Arc<dyn BackendPort>,
    webview: Arc<dyn WebViewPort>,
    runtime: Handle,
    slice: Slice<MobileSyncState>,
    inner: Arc<Mutex<Inner>>,
    cancel: Arc<AtomicBool>,
}

impl Controller {
    pub fn new(
        config: Config,
        backend: Arc<dyn BackendPort>,
        webview: Arc<dyn WebViewPort>,
        runtime: Handle,
        slice: Slice<MobileSyncState>,
    ) -> Self {
        let cached = config.serial_store.cached_bundle();
        Self {
            config: Arc::new(config),
            backend,
            webview,
            runtime,
            slice,
            inner: Arc::new(Mutex::new(Inner {
                bundle: cached,
                bundle_fetched_at: 0,
                trigger: None,
                running: false,
                dismissed_until: 0,
            })),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn current(&self) -> MobileSyncState {
        self.slice.get()
    }

    pub async fn sync_bundle(&self) -> Result<Option<Bundle>, String> {
        let fetched = self
            .backend
            .fetch_bundle(CONTRACT, &self.config.app_version)
            .await
            .map_err(|error| error.to_string())?;
        let now = unix_now();
        let Some(candidate) = fetched else {
            let mut inner = self.inner.lock().await;
            inner.bundle_fetched_at = now;
            return Ok(inner.bundle.clone());
        };
        let accepted = self.accept_bundle(candidate).await?;
        self.inner.lock().await.bundle_fetched_at = now;
        Ok(accepted)
    }

    pub async fn accept_bundle(&self, candidate: Bundle) -> Result<Option<Bundle>, String> {
        let now = unix_now();
        let highest = self.config.serial_store.highest_serial();
        bundle::check(
            &candidate,
            &self.config.keys,
            &self.config.app_version,
            now,
            highest,
        )
        .map_err(|reject| reject.code().to_owned())?;
        self.config
            .serial_store
            .record(&candidate)
            .map_err(|_| Reject::SerialNotSaved.code().to_owned())?;
        let mut inner = self.inner.lock().await;
        inner.bundle = Some(candidate.clone());
        Ok(Some(candidate))
    }

    pub async fn evaluate_snapshot(&self, snapshot: SyncSnapshot) -> MobileSyncState {
        if self.config.keys.is_empty() {
            return self.slice.get();
        }
        let now = unix_now();
        let (running, dismissed_until, cached, should_fetch) = {
            let inner = self.inner.lock().await;
            let stale = inner.bundle.is_none()
                || now.saturating_sub(inner.bundle_fetched_at) >= BUNDLE_REFRESH_SEC;
            (
                inner.running,
                inner.dismissed_until,
                inner.bundle.clone(),
                stale,
            )
        };
        if running {
            return self.slice.get();
        }
        let bundle = if should_fetch {
            match self.sync_bundle().await {
                Ok(Some(b)) => b,
                Ok(None) => match cached {
                    Some(b) => b,
                    None => return self.slice.get(),
                },
                Err(error) => {
                    tracing::warn!(%error, "mobile sync bundle fetch failed");
                    match cached {
                        Some(b) => b,
                        None => return self.slice.get(),
                    }
                }
            }
        } else {
            match cached {
                Some(b) => b,
                None => return self.slice.get(),
            }
        };
        let highest = self.config.serial_store.highest_serial();
        if bundle::check(
            &bundle,
            &self.config.keys,
            &self.config.app_version,
            now,
            highest,
        )
        .is_err()
        {
            return self.slice.get();
        }
        let script = bundle.script.clone();
        let app_version = self.config.app_version.clone();
        let snap = snapshot.clone();
        let described = tokio::task::spawn_blocking(move || {
            sandbox::eval_describe(
                &script,
                DescribeInput {
                    app_version: &app_version,
                    snapshot: &snap,
                },
            )
        })
        .await;
        let Ok(Ok(trigger)) = described else {
            return self.slice.get();
        };
        let mut inner = self.inner.lock().await;
        inner.trigger = Some(trigger.clone());
        if !trigger.should_prompt {
            let cur = self.slice.get();
            if cur.phase == Phase::NeedsConsent || cur.can_start {
                self.slice.set(MobileSyncState::default());
            }
            return self.slice.get();
        }
        if now < dismissed_until {
            let next = MobileSyncState {
                phase: Phase::Idle,
                can_start: true,
                pending: snapshot.pending_total,
                synced: 0,
                failed: 0,
                allow_manual_done: false,
                title_key: trigger.title_key,
                prompt_key: trigger.prompt_key,
                message_key: None,
                error: None,
            };
            self.slice.set(next.clone());
            return next;
        }
        let next = MobileSyncState {
            phase: Phase::NeedsConsent,
            can_start: true,
            pending: snapshot.pending_total,
            synced: 0,
            failed: 0,
            allow_manual_done: false,
            title_key: trigger.title_key,
            prompt_key: trigger.prompt_key,
            message_key: None,
            error: None,
        };
        self.slice.set(next.clone());
        next
    }

    pub async fn start(&self) -> Result<MobileSyncState, RpcError> {
        let has_bundle = self.inner.lock().await.bundle.is_some();
        if !has_bundle && !self.config.keys.is_empty() {
            let _ = self.sync_bundle().await;
        }
        let now = unix_now();
        let bundle = {
            let mut inner = self.inner.lock().await;
            if inner.running {
                return Ok(self.slice.get());
            }
            let Some(bundle) = inner.bundle.clone() else {
                return Err(RpcError::new(
                    "mobile_sync_bundle_missing",
                    "mobile_sync_bundle_missing",
                ));
            };
            let highest = self.config.serial_store.highest_serial();
            bundle::check(
                &bundle,
                &self.config.keys,
                &self.config.app_version,
                now,
                highest,
            )
            .map_err(|reject| RpcError::new(reject.code(), reject.code()))?;
            inner.running = true;
            bundle
        };
        self.cancel.store(false, Ordering::Relaxed);
        let starting = MobileSyncState {
            phase: Phase::Syncing,
            can_start: false,
            pending: self.slice.get().pending,
            synced: 0,
            failed: 0,
            allow_manual_done: false,
            title_key: self.slice.get().title_key,
            prompt_key: self.slice.get().prompt_key,
            message_key: None,
            error: None,
        };
        self.slice.set(starting.clone());

        let this = self.clone();
        self.runtime.spawn(async move {
            this.run_bundle(bundle).await;
        });
        Ok(starting)
    }

    async fn run_bundle(&self, bundle: Bundle) {
        let slice = self.slice.clone();
        let on_progress: Arc<dyn Fn(ProgressUpdate) + Send + Sync> = Arc::new(move |update| {
            let mut state = slice.get();
            if let Some(phase) = update.phase {
                state.phase = phase;
            }
            if let Some(pending) = update.pending {
                state.pending = pending;
            }
            if let Some(synced) = update.synced {
                state.synced = synced;
            }
            if let Some(failed) = update.failed {
                state.failed = failed;
            }
            if let Some(allow_manual_done) = update.allow_manual_done {
                state.allow_manual_done = allow_manual_done;
            }
            if update.message_key.is_some() {
                state.message_key = update.message_key;
            }
            if update.error.is_some() {
                state.error = update.error;
            }
            slice.set(state);
        });

        let config = Arc::clone(&self.config);
        let backend = Arc::clone(&self.backend);
        let webview = Arc::clone(&self.webview);
        let cancel = Arc::clone(&self.cancel);
        let runtime = self.runtime.clone();

        let outcome = tokio::task::spawn_blocking(move || {
            sandbox::eval_run(RunEnv {
                script: &bundle.script,
                app_version: &config.app_version,
                locale: &config.locale,
                allowed_hosts: &bundle.allowed_hosts,
                page_hosts: &bundle.page_hosts,
                consent_granted: true,
                limits: config.limits,
                runtime,
                cancel,
                backend,
                webview,
                on_progress,
            })
        })
        .await;

        let mut next = self.slice.get();
        next.allow_manual_done = false;
        let can_retry = self
            .inner
            .lock()
            .await
            .trigger
            .as_ref()
            .is_some_and(|t| t.should_prompt);
        match outcome {
            Ok(Ok(summary)) => {
                next.synced = summary.synced;
                next.failed = summary.failed;
                if summary.status == "cancelled" {
                    next.phase = Phase::Idle;
                    next.can_start = can_retry;
                } else {
                    next.phase = Phase::Done;
                    next.can_start = false;
                }
                next.error = None;
            }
            Ok(Err(RunError::Cancelled)) => {
                next.phase = Phase::Idle;
                next.can_start = can_retry;
                next.error = None;
            }
            Ok(Err(error)) => {
                next.phase = Phase::Error;
                next.can_start = true;
                next.error = Some(error.code().to_owned());
            }
            Err(_) => {
                next.phase = Phase::Error;
                next.can_start = true;
                next.error = Some("worker_panicked".to_owned());
            }
        }
        let finished_done = next.phase == Phase::Done;
        self.slice.set(next);
        self.inner.lock().await.running = false;
        if finished_done && let Some(hook) = &self.config.on_finish {
            hook();
        }
    }

    pub async fn manual_done(&self) -> MobileSyncState {
        let _ = self.webview.manual_done().await;
        self.slice.get()
    }

    pub async fn cancel(&self) -> MobileSyncState {
        self.cancel.store(true, Ordering::Relaxed);
        let _ = self.webview.close().await;
        self.slice.get()
    }

    pub async fn dismiss(&self) -> MobileSyncState {
        let mut inner = self.inner.lock().await;
        let cooldown = inner
            .trigger
            .as_ref()
            .map(|t| t.cooldown_sec as i64)
            .unwrap_or(900);
        inner.dismissed_until = unix_now() + cooldown;
        let prev = self.slice.get();
        let keep_manual = matches!(prev.phase, Phase::NeedsConsent | Phase::Error)
            || (prev.can_start && prev.phase != Phase::Done);
        let next = if keep_manual {
            MobileSyncState {
                phase: Phase::Idle,
                can_start: true,
                pending: prev.pending,
                title_key: prev.title_key,
                prompt_key: prev.prompt_key,
                ..MobileSyncState::default()
            }
        } else {
            MobileSyncState::default()
        };
        self.slice.set(next.clone());
        next
    }
}

pub fn register(
    app: &mut Builder,
    config: Config,
    backend: Arc<dyn BackendPort>,
    webview: Arc<dyn WebViewPort>,
) -> Controller {
    let slice = app.slice(MOBILE_SYNC_KEY, MobileSyncState::default());
    let controller = Controller::new(config, backend, webview, app.runtime().clone(), slice);
    app.provide(controller.clone());
    app.method("mobile_sync.start", rpc_start);
    app.method("mobile_sync.done", rpc_done);
    app.method("mobile_sync.cancel", rpc_cancel);
    app.method("mobile_sync.dismiss", rpc_dismiss);
    controller
}

async fn rpc_start(app: App, _: ()) -> Result<MobileSyncState, RpcError> {
    app.state::<Controller>().start().await
}

async fn rpc_done(app: App, _: ()) -> Result<MobileSyncState, RpcError> {
    Ok(app.state::<Controller>().manual_done().await)
}

async fn rpc_cancel(app: App, _: ()) -> Result<MobileSyncState, RpcError> {
    Ok(app.state::<Controller>().cancel().await)
}

async fn rpc_dismiss(app: App, _: ()) -> Result<MobileSyncState, RpcError> {
    Ok(app.state::<Controller>().dismiss().await)
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;
