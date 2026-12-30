use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::Slice;
use tokio::runtime::Handle;
use tokio::sync::Mutex;

use crate::backend::BackendPort;
use crate::bundle::{self, Bundle, CONTRACT, Reject};
use crate::rules::OpenTrigger;
use crate::state::{MobileSyncState, Phase};
use crate::window::WebViewPort;

use super::Config;

pub(super) const BUNDLE_REFRESH_SEC: i64 = 300;
pub(super) const SILENT_ERROR_BACKOFF_SEC: i64 = 60;
pub(super) const SILENT_EMPTY_BACKOFF_SEC: i64 = 5;

pub(super) struct Inner {
    pub(super) bundle: Option<Bundle>,
    pub(super) bundle_fetched_at: i64,
    pub(super) trigger: Option<OpenTrigger>,
    pub(super) running: bool,
    pub(super) interactive: bool,
    pub(super) session: u64,
    pub(super) challenge_required: bool,
    pub(super) dismissed_until: i64,
    pub(super) silent_backoff_until: i64,
}

#[derive(Clone)]
pub struct Controller {
    pub(super) config: Arc<Config>,
    pub(super) backend: Arc<dyn BackendPort>,
    pub(super) webview: Arc<dyn WebViewPort>,
    pub(super) runtime: Handle,
    pub(super) slice: Slice<MobileSyncState>,
    pub(super) inner: Arc<Mutex<Inner>>,
    pub(super) cancel: Arc<AtomicBool>,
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
                interactive: false,
                session: 0,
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

    pub async fn reset_session(&self) {
        let mut inner = self.inner.lock().await;
        inner.session = inner.session.wrapping_add(1);
        inner.trigger = None;
        inner.dismissed_until = 0;
        inner.silent_backoff_until = 0;
        inner.challenge_required = false;
        self.slice.set(MobileSyncState::default());
        if inner.running {
            self.cancel.store(true, Ordering::Release);
            drop(inner);
            let _ = self.webview.close().await;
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

pub(super) fn prompt_state(pending: u32, trigger: &OpenTrigger, muted: bool) -> MobileSyncState {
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

pub(super) fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
