use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::oneshot;
use wry::cookie::Cookie;

use crate::guard::{FetchRequest, FetchResponse};
use crate::rules::{CloseRules, LoadEventKind, WindowEvent, WindowOpenOptions};

pub type TraceFn = Arc<dyn Fn(&str) + Send + Sync>;

#[derive(Debug, thiserror::Error)]
pub enum WindowError {
    #[error("denied: {0}")]
    Denied(String),
    #[error("not_open")]
    NotOpen,
    #[error("closed")]
    Closed,
    #[error("platform: {0}")]
    Platform(String),
}

#[async_trait]
pub trait WebViewPort: Send + Sync {
    async fn open(
        &self,
        opts: WindowOpenOptions,
        allowed_hosts: Vec<String>,
        page_hosts: Vec<String>,
    ) -> Result<(), WindowError>;

    async fn navigate(&self, url: String, close_on: Option<CloseRules>) -> Result<(), WindowError>;

    async fn wait_event(
        &self,
        close_on: Option<CloseRules>,
        timeout_ms: u64,
    ) -> Result<WindowEvent, WindowError>;

    async fn fetch(&self, req: FetchRequest) -> Result<FetchResponse, WindowError>;

    async fn manual_done(&self) -> Result<(), WindowError>;

    async fn close(&self) -> Result<(), WindowError>;
}

pub enum WindowCommand {
    Open {
        opts: Box<WindowOpenOptions>,
        allowed_hosts: Vec<String>,
        page_hosts: Vec<String>,
        reply: oneshot::Sender<Result<(), WindowError>>,
    },
    Navigate {
        url: String,
        close_on: Option<Box<CloseRules>>,
        reply: oneshot::Sender<Result<(), WindowError>>,
    },
    WaitEvent {
        close_on: Option<Box<CloseRules>>,
        reply: oneshot::Sender<WindowEvent>,
    },
    Fetch {
        req: FetchRequest,
        reply: oneshot::Sender<FetchResponse>,
    },
    ManualDone {
        reply: oneshot::Sender<()>,
    },
    Close {
        reply: oneshot::Sender<()>,
    },
}

pub(super) struct WindowShared {
    pub(super) allowed_hosts: Vec<String>,
    pub(super) page_hosts: Vec<String>,
    pub(super) close_on: CloseRules,
    pub(super) current_url: Option<String>,
    pub(super) last_load: Option<(LoadEventKind, String)>,
    pub(super) pending_event: Option<WindowEvent>,
    pub(super) pending_cookies: Vec<Cookie<'static>>,
    pub(super) waiter: Option<oneshot::Sender<WindowEvent>>,
    pub(super) fetches: HashMap<u64, oneshot::Sender<FetchResponse>>,
    pub(super) trace: Option<TraceFn>,
}

impl WindowShared {
    pub(super) fn new(
        allowed_hosts: Vec<String>,
        page_hosts: Vec<String>,
        close_on: CloseRules,
        url: String,
        trace: Option<TraceFn>,
    ) -> Self {
        Self {
            allowed_hosts,
            page_hosts,
            close_on,
            current_url: Some(url),
            last_load: None,
            pending_event: None,
            pending_cookies: Vec::new(),
            waiter: None,
            fetches: HashMap::new(),
            trace,
        }
    }

    pub(super) fn emit_trace(&self, msg: &str) {
        if let Some(cb) = &self.trace {
            cb(msg);
        }
    }

    pub(super) fn deliver_event(&mut self, event: WindowEvent) {
        if let Some(waiter) = self.waiter.take() {
            let _ = waiter.send(event);
        } else {
            self.pending_event = Some(event);
        }
    }

    pub(super) fn fail_all_fetches(&mut self, reason: &str) {
        for (_, tx) in self.fetches.drain() {
            let _ = tx.send(FetchResponse {
                status: 0,
                headers: Vec::new(),
                body: String::new(),
                error: Some(reason.to_owned()),
            });
        }
    }
}

pub struct NoopWebView;

#[async_trait]
impl WebViewPort for NoopWebView {
    async fn open(
        &self,
        _opts: WindowOpenOptions,
        _allowed_hosts: Vec<String>,
        _page_hosts: Vec<String>,
    ) -> Result<(), WindowError> {
        Err(WindowError::Denied("no_window".to_owned()))
    }

    async fn navigate(
        &self,
        _url: String,
        _close_on: Option<CloseRules>,
    ) -> Result<(), WindowError> {
        Err(WindowError::Denied("no_window".to_owned()))
    }

    async fn wait_event(
        &self,
        _close_on: Option<CloseRules>,
        _timeout_ms: u64,
    ) -> Result<WindowEvent, WindowError> {
        Ok(WindowEvent::new("user_closed", None))
    }

    async fn fetch(&self, _req: FetchRequest) -> Result<FetchResponse, WindowError> {
        Err(WindowError::Denied("no_window".to_owned()))
    }

    async fn manual_done(&self) -> Result<(), WindowError> {
        Ok(())
    }

    async fn close(&self) -> Result<(), WindowError> {
        Ok(())
    }
}
