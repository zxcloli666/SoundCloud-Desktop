use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::runtime::Handle;

use crate::backend::BackendPort;
use crate::guard::Denied;
use crate::state::{ProgressUpdate, SyncSnapshot};
use crate::window::WebViewPort;

#[derive(Clone, Copy)]
pub struct Limits {
    pub max_calls: u32,
    pub max_time: Duration,
    pub max_memory: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_calls: 256,
            max_time: Duration::from_secs(600),
            max_memory: 32 * 1024 * 1024,
        }
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum RunError {
    #[error("denied: {}", .0.code())]
    Denied(Denied),
    #[error("cancelled")]
    Cancelled,
    #[error("script: {0}")]
    Script(String),
    #[error("sandbox: {0}")]
    Sandbox(String),
}

impl RunError {
    pub fn code(&self) -> &'static str {
        match self {
            RunError::Denied(denied) => denied.code(),
            RunError::Cancelled => "cancelled",
            RunError::Script(_) => "script",
            RunError::Sandbox(_) => "sandbox",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunResult {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub synced: u32,
    #[serde(default)]
    pub failed: u32,
    #[serde(default)]
    pub detail: Option<String>,
}

pub struct DescribeInput<'a> {
    pub app_version: &'a str,
    pub snapshot: &'a SyncSnapshot,
}

pub struct RunEnv<'a> {
    pub script: &'a str,
    pub app_version: &'a str,
    pub locale: &'a str,
    pub allowed_hosts: &'a [String],
    pub page_hosts: &'a [String],
    pub consent_granted: bool,
    pub limits: Limits,
    pub runtime: Handle,
    pub cancel: Arc<AtomicBool>,
    pub backend: Arc<dyn BackendPort>,
    pub webview: Arc<dyn WebViewPort>,
    pub on_progress: Arc<dyn Fn(ProgressUpdate) + Send + Sync>,
}
