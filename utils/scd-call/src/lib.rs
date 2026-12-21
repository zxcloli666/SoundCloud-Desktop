pub mod candidates;
mod flag;
pub mod nodes;
mod rpc;
mod supervisor;
#[cfg(test)]
mod supervisor_tests;

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use sc_app::{Builder, Slice};
use sc_auth::Auth;
use sc_net::Net;
use sc_store::{Doc, Error as StoreError, Store};
use serde::{Deserialize, Serialize};
use tokio::runtime::Handle;
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::flag::CallFlag;
use crate::nodes::{DEFAULT_DEADLINE, DEFAULT_STALL};

pub use crate::rpc::{CallSetEnabledArgs, STAR_REQUIRED};

pub const SLICE_KEY: &str = "call.state";

const INITIAL_BACKOFF: Duration = Duration::from_secs(5);
const MAX_BACKOFF: Duration = Duration::from_secs(300);

#[derive(Debug, Clone)]
pub struct CallConfig {
    pub autostart: bool,
    pub override_endpoint: Option<String>,
    pub probe_deadline: Duration,
    pub probe_stall: Duration,
    pub initial_backoff: Duration,
    pub max_backoff: Duration,
}

impl CallConfig {
    pub fn system() -> Self {
        Self {
            autostart: true,
            override_endpoint: None,
            probe_deadline: DEFAULT_DEADLINE,
            probe_stall: DEFAULT_STALL,
            initial_backoff: INITIAL_BACKOFF,
            max_backoff: MAX_BACKOFF,
        }
    }

    pub fn disabled() -> Self {
        Self {
            autostart: false,
            ..Self::system()
        }
    }

    pub fn with_override_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.override_endpoint = Some(endpoint.into());
        self
    }
}

impl Default for CallConfig {
    fn default() -> Self {
        Self::system()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CallStatus {
    Disabled,
    Connecting,
    Provisioning,
    Active,
    Failed { error: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct CallState {
    pub enabled: bool,
    pub available: bool,
    pub device_id: String,
    pub status: CallStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetEnabledError {
    StarRequired,
    Store(String),
}

impl fmt::Display for SetEnabledError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StarRequired => {
                f.write_str("STAR subscription is required to disable the call proxy")
            }
            Self::Store(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for SetEnabledError {}

struct RuntimeState {
    generation: u64,
    available: bool,
    task: Option<AbortHandle>,
}

#[derive(Clone)]
pub struct CallHandle {
    doc: Doc<CallFlag>,
    slice: Slice<CallState>,
    device_id: Arc<str>,
    pub(crate) net: Net,
    auth: Auth,
    runtime: Handle,
    pub(crate) app_version: String,
    pub(crate) config: Arc<CallConfig>,
    op_lock: Arc<tokio::sync::Mutex<()>>,
    inner: Arc<Mutex<RuntimeState>>,
}

impl CallHandle {
    pub fn state(&self) -> CallState {
        self.slice.get()
    }

    pub fn device_id(&self) -> &str {
        &self.device_id
    }

    pub fn slice(&self) -> &Slice<CallState> {
        &self.slice
    }

    pub fn state_label(&self) -> &'static str {
        let state = self.slice.get();
        if !state.enabled {
            return "off";
        }
        match state.status {
            CallStatus::Disabled => "starting",
            CallStatus::Connecting => "connecting",
            CallStatus::Provisioning => "provisioning",
            CallStatus::Active => "active",
            CallStatus::Failed { .. } => "failed",
        }
    }

    pub async fn set_enabled(&self, enabled: bool) -> Result<CallState, SetEnabledError> {
        let _guard = self.op_lock.lock().await;
        if !enabled && !self.auth.premium() {
            return Err(SetEnabledError::StarRequired);
        }
        self.doc.set(CallFlag { enabled });
        self.doc
            .flush()
            .await
            .map_err(|error| SetEnabledError::Store(error.to_string()))?;

        let mut inner = self.lock();
        inner.generation += 1;
        let generation = inner.generation;
        if let Some(task) = inner.task.take() {
            task.abort();
        }
        let status = if enabled && inner.available {
            CallStatus::Connecting
        } else {
            CallStatus::Disabled
        };
        let state = self.publish(enabled, inner.available, status);
        if enabled && inner.available {
            let runner = self.clone();
            let task = self.runtime.spawn(async move {
                supervisor::run(runner, generation).await;
            });
            inner.task = Some(task.abort_handle());
        }
        Ok(state)
    }

    pub fn shutdown(&self) {
        let mut inner = self.lock();
        inner.generation += 1;
        if let Some(task) = inner.task.take() {
            task.abort();
        }
    }

    pub async fn flush(&self) -> Result<(), StoreError> {
        self.doc.flush().await
    }

    pub(crate) fn is_current(&self, generation: u64) -> bool {
        self.lock().generation == generation
    }

    pub(crate) fn is_disabled_state(&self) -> bool {
        matches!(self.slice.get().status, CallStatus::Disabled)
    }

    pub(crate) fn set_status(&self, generation: u64, status: CallStatus) {
        let inner = self.lock();
        if inner.generation != generation {
            return;
        }
        let enabled = self.doc.get().enabled;
        self.publish(enabled, inner.available, status);
    }

    pub(crate) fn mark_unavailable(&self, generation: u64) {
        let mut inner = self.lock();
        if inner.generation != generation {
            return;
        }
        inner.available = false;
        let enabled = self.doc.get().enabled;
        self.publish(enabled, false, CallStatus::Disabled);
    }

    fn lock(&self) -> MutexGuard<'_, RuntimeState> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn publish(&self, enabled: bool, available: bool, status: CallStatus) -> CallState {
        let next = CallState {
            enabled,
            available,
            device_id: self.device_id.to_string(),
            status,
        };
        if self.slice.get() != next {
            self.slice.set(next.clone());
        }
        next
    }
}

pub fn register(
    app: &mut Builder,
    store: &Store,
    net: Net,
    auth: Auth,
    device_id: String,
    config: CallConfig,
) -> Result<CallHandle, StoreError> {
    let doc = flag::open(store, &app.config().data_dir)?;
    let enabled = doc.get().enabled;
    let available = !config.autostart
        || !matches!(call_client::IdentityStore::default_path(), Err(err) if err.is_disabled());
    let autostart = config.autostart && enabled && available;
    let initial = CallState {
        enabled,
        available,
        device_id: device_id.clone(),
        status: if autostart {
            CallStatus::Connecting
        } else {
            CallStatus::Disabled
        },
    };
    let slice = app.slice(SLICE_KEY, initial);
    let handle = CallHandle {
        doc,
        slice,
        device_id: Arc::from(device_id),
        net,
        auth,
        runtime: app.runtime().clone(),
        app_version: app.config().version.clone(),
        config: Arc::new(config),
        op_lock: Arc::new(tokio::sync::Mutex::new(())),
        inner: Arc::new(Mutex::new(RuntimeState {
            generation: u64::from(autostart),
            available,
            task: None,
        })),
    };
    if autostart {
        let mut inner = handle.lock();
        let runner = handle.clone();
        let task = handle.runtime.spawn(async move {
            supervisor::run(runner, 1).await;
        });
        inner.task = Some(task.abort_handle());
    }
    app.provide(handle.clone());
    rpc::register_methods(app);
    Ok(handle)
}
