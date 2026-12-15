use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::{App, Builder, Slice};
use sc_rpc::RpcError;
use tokio::runtime::Handle;
use tokio::sync::Mutex;

use crate::backend::BackendPort;
use crate::bundle::{self, Bundle, CONTRACT, Keys, Reject};
use crate::guard::Denied;
use crate::rules::OpenTrigger;
use crate::sandbox::{self, DescribeInput, Limits, RunEnv, RunError};
use crate::serial::SerialStore;
use crate::state::{MOBILE_SYNC_KEY, MobileSyncState, Phase, ProgressUpdate, SyncSnapshot};
use crate::window::WebViewPort;

const BUNDLE_REFRESH_SEC: i64 = 300;
const SILENT_ERROR_BACKOFF_SEC: i64 = 60;
const SILENT_EMPTY_BACKOFF_SEC: i64 = 5;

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
    challenge_required: bool,
    dismissed_until: i64,
    silent_backoff_until: i64,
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
                challenge_required: false,
                dismissed_until: 0,
                silent_backoff_until: 0,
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
        tracing::info!(serial = candidate.serial, "[MobileSync] bundle accepted");
        let mut inner = self.inner.lock().await;
        inner.bundle = Some(candidate.clone());
        Ok(Some(candidate))
    }

    pub async fn evaluate_snapshot(&self, snapshot: SyncSnapshot) -> MobileSyncState {
        if self.config.keys.is_empty() {
            return self.slice.get();
        }
        let now = unix_now();
        let (running, cached, should_fetch) = {
            let inner = self.inner.lock().await;
            let stale = inner.bundle.is_none()
                || now.saturating_sub(inner.bundle_fetched_at) >= BUNDLE_REFRESH_SEC;
            (inner.running, inner.bundle.clone(), stale)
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
        if inner.running {
            return self.slice.get();
        }
        inner.trigger = Some(trigger.clone());
        if !trigger.should_prompt {
            let cur = self.slice.get();
            if cur.phase == Phase::NeedsConsent || cur.can_start {
                self.slice.set(MobileSyncState::default());
            }
            return self.slice.get();
        }

        if inner.challenge_required {
            let next = prompt_state(
                snapshot.pending_total,
                &trigger,
                now < inner.dismissed_until,
            );
            self.slice.set(next.clone());
            return next;
        }

        if now < inner.silent_backoff_until {
            let next = prompt_state(snapshot.pending_total, &trigger, true);
            self.slice.set(next.clone());
            return next;
        }

        inner.running = true;
        drop(inner);
        self.cancel.store(false, Ordering::Relaxed);
        let this = self.clone();
        let pending = snapshot.pending_total;
        self.runtime.spawn(async move {
            this.run_bundle(bundle, false, pending, Some(trigger)).await;
        });
        self.slice.get()
    }

    pub async fn start(&self) -> Result<MobileSyncState, RpcError> {
        let has_bundle = self.inner.lock().await.bundle.is_some();
        if !has_bundle && !self.config.keys.is_empty() {
            let _ = self.sync_bundle().await;
        }
        let now = unix_now();
        let (bundle, trigger) = {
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
            inner.silent_backoff_until = 0;
            (bundle, inner.trigger.clone())
        };
        self.cancel.store(false, Ordering::Relaxed);
        let prev = self.slice.get();
        let starting = MobileSyncState {
            phase: Phase::Syncing,
            can_start: false,
            pending: prev.pending,
            synced: 0,
            failed: 0,
            allow_manual_done: false,
            title_key: prev.title_key,
            prompt_key: prev.prompt_key,
            message_key: None,
            error: None,
        };
        self.slice.set(starting.clone());

        let this = self.clone();
        let pending = prev.pending;
        self.runtime.spawn(async move {
            this.run_bundle(bundle, true, pending, trigger).await;
        });
        Ok(starting)
    }

    async fn run_bundle(
        &self,
        bundle: Bundle,
        interactive: bool,
        pending: u32,
        trigger: Option<OpenTrigger>,
    ) {
        let on_progress: Arc<dyn Fn(ProgressUpdate) + Send + Sync> = if interactive {
            let slice = self.slice.clone();
            Arc::new(move |update| {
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
            })
        } else {
            Arc::new(|_| {})
        };

        let config = Arc::clone(&self.config);
        let backend = Arc::clone(&self.backend);
        let webview = Arc::clone(&self.webview);
        let cancel = Arc::clone(&self.cancel);
        let runtime = self.runtime.clone();

        tracing::info!(interactive, pending, "[MobileSync] starting run");
        let outcome = tokio::task::spawn_blocking(move || {
            sandbox::eval_run(RunEnv {
                script: &bundle.script,
                app_version: &config.app_version,
                locale: &config.locale,
                allowed_hosts: &bundle.allowed_hosts,
                page_hosts: &bundle.page_hosts,
                consent_granted: interactive,
                limits: config.limits,
                runtime,
                cancel,
                backend,
                webview,
                on_progress,
            })
        })
        .await;

        let now = unix_now();
        let mut notify_finish = false;

        if !interactive {
            let mut inner = self.inner.lock().await;
            let trig = trigger
                .or_else(|| inner.trigger.clone())
                .unwrap_or_default();
            match outcome {
                Ok(Ok(summary)) if summary.status == "challenge_required" => {
                    tracing::info!(
                        synced = summary.synced,
                        "[MobileSync] challenge required, prompting user"
                    );
                    inner.challenge_required = true;
                    let remaining = pending.saturating_sub(summary.synced).max(1);
                    let next = prompt_state(remaining, &trig, now < inner.dismissed_until);
                    self.slice.set(next);
                    notify_finish = summary.synced > 0;
                }
                Ok(Err(RunError::Denied(Denied::NoConsent))) => {
                    tracing::info!("[MobileSync] legacy bundle requires consent, prompting user");
                    inner.challenge_required = true;
                    let next = prompt_state(pending.max(1), &trig, now < inner.dismissed_until);
                    self.slice.set(next);
                }
                Ok(Ok(summary)) if summary.status == "done" => {
                    tracing::info!(
                        synced = summary.synced,
                        failed = summary.failed,
                        "[MobileSync] silent run done"
                    );
                    inner.challenge_required = false;
                    if summary.synced == 0 && summary.failed == 0 {
                        inner.silent_backoff_until = now + SILENT_EMPTY_BACKOFF_SEC;
                    } else if summary.failed > 0 {
                        inner.silent_backoff_until = now + SILENT_ERROR_BACKOFF_SEC;
                    }
                    self.slice.set(MobileSyncState::default());
                    notify_finish = summary.synced > 0;
                }
                other => {
                    tracing::warn!(outcome = ?other, "[MobileSync] silent run failed, backing off");
                    inner.silent_backoff_until = now + SILENT_ERROR_BACKOFF_SEC;
                    let next = prompt_state(pending.max(1), &trig, true);
                    self.slice.set(next);
                }
            }
            inner.running = false;
            drop(inner);
            if notify_finish && let Some(hook) = &self.config.on_finish {
                hook();
            }
            return;
        }

        let mut inner = self.inner.lock().await;
        let can_retry = inner.trigger.as_ref().is_some_and(|t| t.should_prompt);
        let trig = trigger
            .or_else(|| inner.trigger.clone())
            .unwrap_or_default();
        let mut next = self.slice.get();
        next.allow_manual_done = false;
        match outcome {
            Ok(Ok(summary)) if summary.status == "challenge_required" => {
                inner.challenge_required = true;
                next = prompt_state(pending.saturating_sub(summary.synced).max(1), &trig, false);
                notify_finish = summary.synced > 0;
            }
            Ok(Ok(summary)) => {
                next.synced = summary.synced;
                next.failed = summary.failed;
                if summary.status == "cancelled" {
                    inner.challenge_required = true;
                    next.phase = Phase::Idle;
                    next.can_start = can_retry;
                    next.error = None;
                } else if summary.status == "error" {
                    inner.challenge_required = true;
                    next.phase = Phase::Error;
                    next.can_start = true;
                    next.error = summary.detail.or_else(|| Some("run_error".to_owned()));
                    notify_finish = summary.synced > 0;
                } else {
                    if summary.failed == 0 || summary.synced > 0 {
                        inner.challenge_required = false;
                        inner.dismissed_until = 0;
                        inner.silent_backoff_until = 0;
                    }
                    next.phase = Phase::Done;
                    next.can_start = false;
                    next.error = None;
                    notify_finish = true;
                }
            }
            Ok(Err(RunError::Cancelled)) => {
                inner.challenge_required = true;
                next.phase = Phase::Idle;
                next.can_start = can_retry;
                next.error = None;
            }
            Ok(Err(error)) => {
                inner.challenge_required = true;
                next.phase = Phase::Error;
                next.can_start = true;
                next.error = Some(error.code().to_owned());
            }
            Err(_) => {
                inner.challenge_required = true;
                next.phase = Phase::Error;
                next.can_start = true;
                next.error = Some("worker_panicked".to_owned());
            }
        }
        tracing::info!(
            phase = ?next.phase,
            synced = next.synced,
            failed = next.failed,
            error = ?next.error,
            "[MobileSync] interactive run finished"
        );
        self.slice.set(next);
        inner.running = false;
        drop(inner);
        if notify_finish && let Some(hook) = &self.config.on_finish {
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

fn prompt_state(pending: u32, trigger: &OpenTrigger, muted: bool) -> MobileSyncState {
    MobileSyncState {
        phase: if muted {
            Phase::Idle
        } else {
            Phase::NeedsConsent
        },
        can_start: true,
        pending,
        synced: 0,
        failed: 0,
        allow_manual_done: false,
        title_key: trigger.title_key.clone(),
        prompt_key: trigger.prompt_key.clone(),
        message_key: None,
        error: None,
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
