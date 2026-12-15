use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::{Map, Value};
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event::WindowEvent as TaoWindowEvent;
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};
use tao::window::{Window, WindowBuilder, WindowId};
use tokio::sync::oneshot;
use wry::cookie::Cookie;
use wry::{NewWindowResponse, PageLoadEvent, WebContext, WebView, WebViewBuilder};

#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
#[cfg(target_os = "linux")]
use wry::WebViewBuilderExtUnix;

use crate::guard::{self, FetchRequest, FetchResponse};
use crate::rules::{CloseRules, LoadEventKind, WindowEvent, WindowOpenOptions};

const BRIDGE_JS: &str = include_str!("bridge.js");
const DEFAULT_TITLE: &str = "SoundCloud Sync";
const MIN_WIDTH: f64 = 360.0;
const MIN_HEIGHT: f64 = 480.0;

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

#[derive(Deserialize)]
struct IpcMessage {
    kind: String,
    #[serde(default)]
    id: u64,
    #[serde(default)]
    status: u16,
    #[serde(default)]
    headers: Vec<(String, String)>,
    #[serde(default)]
    body: String,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    detail: Option<String>,
    #[serde(default)]
    origin: Option<String>,
    #[serde(default)]
    payload: Option<Map<String, Value>>,
}

struct WindowShared {
    allowed_hosts: Vec<String>,
    page_hosts: Vec<String>,
    close_on: CloseRules,
    current_url: Option<String>,
    last_load: Option<(LoadEventKind, String)>,
    pending_event: Option<WindowEvent>,
    pending_cookies: Vec<Cookie<'static>>,
    waiter: Option<oneshot::Sender<WindowEvent>>,
    fetches: HashMap<u64, oneshot::Sender<FetchResponse>>,
    trace: Option<TraceFn>,
}

impl WindowShared {
    fn new(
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

    fn emit_trace(&self, msg: &str) {
        if let Some(cb) = &self.trace {
            cb(msg);
        }
    }

    fn deliver_event(&mut self, event: WindowEvent) {
        if let Some(waiter) = self.waiter.take() {
            let _ = waiter.send(event);
        } else {
            self.pending_event = Some(event);
        }
    }

    fn fail_all_fetches(&mut self, reason: &str) {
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

struct ActiveWindow {
    window: Window,
    webview: WebView,
    shared: Arc<Mutex<WindowShared>>,
}

pub struct WindowHost {
    web_context: WebContext,
    active: Option<ActiveWindow>,
    next_fetch_id: AtomicU64,
    trace: Option<TraceFn>,
}

impl WindowHost {
    pub fn new(data_dir: Option<PathBuf>) -> Self {
        Self {
            web_context: make_web_context(data_dir),
            active: None,
            next_fetch_id: AtomicU64::new(1),
            trace: None,
        }
    }

    pub fn with_trace(mut self, trace: TraceFn) -> Self {
        self.trace = Some(trace);
        self
    }

    pub fn owns(&self, id: WindowId) -> bool {
        self.active.as_ref().is_some_and(|a| a.window.id() == id)
    }

    pub fn close(&mut self) {
        self.close_internal("closed");
    }

    pub fn on_window_event(&mut self, id: WindowId, event: &TaoWindowEvent<'_>) -> bool {
        if !self.owns(id) {
            return false;
        }
        if matches!(event, TaoWindowEvent::CloseRequested) {
            self.close_internal("user_closed");
        }
        true
    }

    pub fn handle<E: 'static>(&mut self, target: &EventLoopWindowTarget<E>, cmd: WindowCommand) {
        match cmd {
            WindowCommand::Open {
                opts,
                allowed_hosts,
                page_hosts,
                reply,
            } => {
                let res = self.open_internal(target, *opts, allowed_hosts, page_hosts);
                let _ = reply.send(res);
            }
            WindowCommand::Navigate {
                url,
                close_on,
                reply,
            } => {
                let res = self.navigate_internal(url, close_on.map(|rules| *rules));
                let _ = reply.send(res);
            }
            WindowCommand::WaitEvent { close_on, reply } => {
                self.wait_internal(close_on.map(|rules| *rules), reply);
            }
            WindowCommand::Fetch { req, reply } => {
                self.fetch_internal(req, reply);
            }
            WindowCommand::ManualDone { reply } => {
                if let Some(active) = &self.active
                    && let Ok(mut shared) = active.shared.lock()
                    && shared.close_on.manual_done
                {
                    let url = shared.current_url.clone();
                    shared.deliver_event(WindowEvent::new("manual_done", url));
                }
                let _ = reply.send(());
            }
            WindowCommand::Close { reply } => {
                self.close_internal("closed");
                let _ = reply.send(());
            }
        }
    }

    fn open_internal<E: 'static>(
        &mut self,
        target: &EventLoopWindowTarget<E>,
        opts: WindowOpenOptions,
        allowed_hosts: Vec<String>,
        page_hosts: Vec<String>,
    ) -> Result<(), WindowError> {
        if !guard::page_on(&opts.url, &page_hosts) {
            return Err(WindowError::Denied("page_host".to_owned()));
        }
        if self.active.is_some() {
            self.flush_pending_cookies();
            let active = self.active.as_ref().expect("active window checked above");
            if let Ok(mut shared) = active.shared.lock() {
                shared.allowed_hosts = allowed_hosts;
                shared.page_hosts = page_hosts;
                shared.close_on = opts.close_on;
                shared.current_url = Some(opts.url.clone());
                shared.last_load = None;
                shared.pending_event = None;
            }
            if let Some(title) = opts.title.as_deref() {
                active.window.set_title(title);
            }
            active.window.set_visible(opts.visible);
            if opts.visible {
                active.window.set_focus();
            }
            active
                .webview
                .load_url(&opts.url)
                .map_err(|error| WindowError::Platform(error.to_string()))?;
            return Ok(());
        }

        let width = opts.width.clamp(MIN_WIDTH, 1400.0);
        let height = opts.height.clamp(MIN_HEIGHT, 1100.0);
        let title = opts.title.as_deref().unwrap_or(DEFAULT_TITLE);
        let window_builder = WindowBuilder::new()
            .with_title(title)
            .with_inner_size(LogicalSize::new(width, height))
            .with_min_inner_size(LogicalSize::new(MIN_WIDTH, MIN_HEIGHT))
            .with_visible(opts.visible)
            .with_focused(opts.visible);
        #[cfg(target_os = "windows")]
        let window_builder = {
            use tao::platform::windows::WindowBuilderExtWindows;
            window_builder.with_skip_taskbar(!opts.visible)
        };
        let window = window_builder
            .build(target)
            .map_err(|error| WindowError::Platform(error.to_string()))?;
        if opts.visible {
            center_window(&window);
        }

        let shared = Arc::new(Mutex::new(WindowShared::new(
            allowed_hosts,
            page_hosts,
            opts.close_on,
            opts.url.clone(),
            self.trace.clone(),
        )));

        let nav_shared = Arc::clone(&shared);
        let load_shared = Arc::clone(&shared);
        let ipc_shared = Arc::clone(&shared);

        let builder = WebViewBuilder::new_with_web_context(&mut self.web_context)
            .with_url(opts.url.as_str())
            .with_visible(true)
            .with_focused(opts.visible)
            .with_devtools(cfg!(debug_assertions))
            .with_initialization_script(BRIDGE_JS)
            .with_ipc_handler(move |request| {
                handle_ipc(&ipc_shared, request.body());
            })
            .with_navigation_handler(move |raw| handle_navigation(&nav_shared, &raw))
            .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
            .with_on_page_load_handler(move |event, loaded_url| {
                handle_page_load(&load_shared, event, loaded_url);
            });

        let webview = attach_webview(builder, &window)
            .map_err(|error| WindowError::Platform(error.to_string()))?;

        self.active = Some(ActiveWindow {
            window,
            webview,
            shared,
        });
        Ok(())
    }

    fn navigate_internal(
        &mut self,
        url: String,
        close_on: Option<CloseRules>,
    ) -> Result<(), WindowError> {
        self.flush_pending_cookies();
        let active = self.active.as_ref().ok_or(WindowError::NotOpen)?;
        let allowed = active
            .shared
            .lock()
            .map(|s| guard::page_on(&url, &s.page_hosts))
            .unwrap_or(false);
        if !allowed {
            return Err(WindowError::Denied("page_host".to_owned()));
        }
        if let Ok(mut shared) = active.shared.lock() {
            if let Some(rules) = close_on {
                shared.close_on = rules;
            }
            shared.current_url = Some(url.clone());
            shared.last_load = None;
            shared.pending_event = None;
        }
        active
            .webview
            .load_url(&url)
            .map_err(|error| WindowError::Platform(error.to_string()))
    }

    fn wait_internal(&mut self, close_on: Option<CloseRules>, reply: oneshot::Sender<WindowEvent>) {
        let Some(active) = &self.active else {
            let _ = reply.send(WindowEvent::new("user_closed", None));
            return;
        };
        if let Ok(mut shared) = active.shared.lock() {
            if let Some(rules) = close_on {
                shared.close_on = rules;
            }
            if let Some(event) = shared.pending_event.take() {
                let _ = reply.send(event);
                return;
            }
            if let Some((kind, url)) = shared.last_load.clone()
                && let Some(matched) = shared.close_on.check_load(kind, &url)
            {
                let _ = reply.send(matched);
                return;
            }
            if let Some(url) = shared.current_url.clone()
                && let Some(matched) = shared.close_on.check_navigation(&url)
            {
                let _ = reply.send(matched);
                return;
            }
            shared.waiter = Some(reply);
        }
    }

    fn fetch_internal(&mut self, req: FetchRequest, reply: oneshot::Sender<FetchResponse>) {
        self.flush_pending_cookies();
        let Some(active) = &self.active else {
            let _ = reply.send(FetchResponse {
                status: 0,
                headers: Vec::new(),
                body: String::new(),
                error: Some("window_not_open".to_owned()),
            });
            return;
        };
        let id = self.next_fetch_id.fetch_add(1, Ordering::Relaxed);
        let payload = match serde_json::to_string(&req) {
            Ok(json) => json,
            Err(error) => {
                let _ = reply.send(FetchResponse {
                    status: 0,
                    headers: Vec::new(),
                    body: String::new(),
                    error: Some(error.to_string()),
                });
                return;
            }
        };
        if let Ok(mut shared) = active.shared.lock() {
            shared.fetches.insert(id, reply);
        }
        let script = format!(
            "try{{{BRIDGE_JS}\nwindow.__scdMobileSyncFetch({id},{payload});}}catch(e){{if(window.ipc)window.ipc.postMessage(JSON.stringify({{kind:'fetch_result',id:{id},status:0,headers:[],body:'',error:String(e)}}));}}"
        );
        if let Err(error) = active.webview.evaluate_script(&script)
            && let Ok(mut shared) = active.shared.lock()
            && let Some(tx) = shared.fetches.remove(&id)
        {
            let _ = tx.send(FetchResponse {
                status: 0,
                headers: Vec::new(),
                body: String::new(),
                error: Some(error.to_string()),
            });
        }
    }

    fn flush_pending_cookies(&mut self) {
        let Some(active) = &self.active else {
            return;
        };
        let cookies = active
            .shared
            .lock()
            .map(|mut s| std::mem::take(&mut s.pending_cookies))
            .unwrap_or_default();
        if cookies.is_empty() {
            return;
        }
        let existing = active.webview.cookies().unwrap_or_default();
        for cookie in cookies {
            let name = cookie.name().to_owned();
            let domain = cookie.domain().unwrap_or("").to_owned();
            for old in &existing {
                if old.name() == name && cookie_domain_applies_to_host(old.domain(), &domain) {
                    let _ = active.webview.delete_cookie(old);
                }
            }
            match active.webview.set_cookie(&cookie) {
                Ok(()) => {
                    if let Ok(shared) = active.shared.lock() {
                        shared.emit_trace(&format!("cookie applied name={name} domain={domain}"));
                    }
                }
                Err(error) => {
                    tracing::warn!(
                        name = %name,
                        domain = %domain,
                        error = %error,
                        "failed to apply webview cookie"
                    );
                    if let Ok(shared) = active.shared.lock() {
                        shared.emit_trace(&format!(
                            "cookie ERROR name={name} domain={domain} err={error}"
                        ));
                    }
                }
            }
        }
    }

    fn close_internal(&mut self, reason: &str) {
        if let Some(active) = self.active.take()
            && let Ok(mut shared) = active.shared.lock()
        {
            let url = shared.current_url.clone();
            shared.fail_all_fetches(reason);
            shared.deliver_event(WindowEvent::new(reason, url));
        }
    }
}

fn is_internal_about_url(raw: &str) -> bool {
    raw == "about:blank" || raw == "about:srcdoc"
}

fn handle_navigation(shared: &Arc<Mutex<WindowShared>>, raw: &str) -> bool {
    let Ok(mut state) = shared.lock() else {
        return false;
    };
    if is_internal_about_url(raw) {
        state.emit_trace(&format!("nav allow {raw}"));
        return true;
    }
    if !guard::page_on(raw, &state.page_hosts) {
        state.emit_trace(&format!("nav BLOCKED {raw}"));
        tracing::warn!(url = raw, "mobile sync navigation blocked by page_hosts");
        return false;
    }
    state.emit_trace(&format!("nav allow {raw}"));
    state.current_url = Some(raw.to_owned());
    if let Some(event) = state.close_on.check_navigation(raw) {
        state.deliver_event(event);
    }
    true
}

fn handle_page_load(shared: &Arc<Mutex<WindowShared>>, event: PageLoadEvent, loaded_url: String) {
    let Ok(mut state) = shared.lock() else {
        return;
    };
    let kind = match event {
        PageLoadEvent::Started => LoadEventKind::Started,
        PageLoadEvent::Finished => LoadEventKind::Finished,
    };
    state.emit_trace(&format!("load {kind:?} {loaded_url}"));
    if is_internal_about_url(&loaded_url) {
        return;
    }
    state.current_url = Some(loaded_url.clone());
    state.last_load = Some((kind, loaded_url.clone()));
    if let Some(matched) = state.close_on.check_load(kind, &loaded_url) {
        state.deliver_event(matched);
    }
}

fn handle_ipc(shared: &Arc<Mutex<WindowShared>>, raw: &str) {
    let Ok(msg) = serde_json::from_str::<IpcMessage>(raw) else {
        return;
    };
    if msg.kind == "page_event" {
        if let Ok(state) = shared.lock()
            && let Some(detail) = msg.detail.as_deref()
        {
            state.emit_trace(&format!("page_event {detail}"));
        }
        return;
    }
    if msg.kind == "post_message" {
        let origin = msg.origin.as_deref().unwrap_or("");
        let Some(payload) = msg.payload.as_ref() else {
            return;
        };
        let Ok(mut state) = shared.lock() else {
            return;
        };
        let mut keys: Vec<&str> = payload.keys().map(String::as_str).collect();
        keys.sort_unstable();
        state.emit_trace(&format!(
            "ipc post_message origin={origin} keys={}",
            keys.join(",")
        ));
        let Some(rule) = state.close_on.post_message.clone() else {
            return;
        };
        if !rule.matches(origin, payload, &state.page_hosts) {
            return;
        }
        if let Some(cookie_field) = rule.apply_cookie_field.as_deref() {
            let Some(raw_cookie) = payload.get(cookie_field).and_then(Value::as_str) else {
                return;
            };
            match parse_allowed_cookie(
                raw_cookie,
                rule.cookie_domain.as_deref(),
                &state.allowed_hosts,
            ) {
                Ok(cookie) => {
                    state.emit_trace(&format!(
                        "ipc post_message matched; queued cookie name={} domain={}",
                        cookie.name(),
                        cookie.domain().unwrap_or("")
                    ));
                    state.pending_cookies.push(cookie);
                }
                Err(reason) => {
                    state.emit_trace(&format!("ipc post_message cookie skipped: {reason}"));
                    return;
                }
            }
        } else {
            state.emit_trace("ipc post_message matched");
        }
        let url = state.current_url.clone();
        state.deliver_event(WindowEvent::new("post_message", url));
        return;
    }
    if msg.kind != "fetch_result" {
        return;
    }
    if let Ok(mut state) = shared.lock() {
        state.emit_trace(&format!(
            "ipc fetch_result id={} status={} err={:?}",
            msg.id, msg.status, msg.error
        ));
        if let Some(tx) = state.fetches.remove(&msg.id) {
            let _ = tx.send(FetchResponse {
                status: msg.status,
                headers: guard::strip_sensitive_response_headers(msg.headers),
                body: msg.body,
                error: msg.error,
            });
        }
    }
}

fn parse_allowed_cookie(
    raw: &str,
    override_domain: Option<&str>,
    allowed_hosts: &[String],
) -> Result<Cookie<'static>, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 8192 {
        return Err("empty_or_too_long");
    }
    if trimmed.bytes().any(|b| b == b'\r' || b == b'\n' || b == 0) {
        return Err("bad_chars");
    }
    let mut cookie = Cookie::parse(trimmed.to_owned()).map_err(|_| "invalid_cookie")?;
    if cookie.name().trim().is_empty() || cookie.value().trim().is_empty() {
        return Err("empty_cookie");
    }
    if cookie
        .max_age()
        .is_some_and(|duration| duration.whole_seconds() <= 0)
    {
        return Err("expired_cookie");
    }
    let candidate = override_domain
        .or_else(|| cookie.domain())
        .map(|d| d.trim().trim_start_matches('.').to_ascii_lowercase())
        .filter(|d| !d.is_empty())
        .ok_or("missing_cookie_domain")?;
    if !guard::valid_host(&candidate) || !guard::host_matches_list(&candidate, allowed_hosts) {
        return Err("foreign_cookie_domain");
    }
    cookie.set_domain(candidate);
    if cookie.path().is_none_or(|p| p.is_empty()) {
        cookie.set_path("/");
    }
    cookie.set_secure(true);
    Ok(cookie)
}

fn cookie_domain_applies_to_host(existing_domain: Option<&str>, target_host: &str) -> bool {
    let Some(existing) = existing_domain else {
        return false;
    };
    let domain = existing.trim().trim_start_matches('.').to_ascii_lowercase();
    let target = target_host
        .trim()
        .trim_start_matches('.')
        .to_ascii_lowercase();
    if domain.is_empty() || target.is_empty() {
        return false;
    }
    target == domain || target.ends_with(&format!(".{domain}"))
}

fn make_web_context(data_dir: Option<PathBuf>) -> WebContext {
    #[cfg(any(windows, target_os = "linux"))]
    {
        WebContext::new(data_dir)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = data_dir;
        WebContext::new(None)
    }
}

fn attach_webview(builder: WebViewBuilder<'_>, window: &Window) -> wry::Result<WebView> {
    #[cfg(target_os = "linux")]
    {
        let vbox = window
            .default_vbox()
            .ok_or(wry::Error::UnsupportedWindowHandle)?;
        builder.build_gtk(vbox)
    }
    #[cfg(not(target_os = "linux"))]
    {
        builder.build(window)
    }
}

fn center_window(window: &Window) {
    let Some(monitor) = window
        .current_monitor()
        .or_else(|| window.primary_monitor())
    else {
        return;
    };
    let mpos = monitor.position();
    let msize = monitor.size();
    let wsize = window.outer_size();
    let x = mpos.x + ((msize.width as i32 - wsize.width as i32) / 2);
    let y = mpos.y + ((msize.height as i32 - wsize.height as i32) / 2);
    window.set_outer_position(PhysicalPosition::new(x, y));
}

pub struct TaoWindowPort<E: 'static> {
    proxy: Mutex<EventLoopProxy<E>>,
    wrap: fn(WindowCommand) -> E,
}

impl<E: 'static> Clone for TaoWindowPort<E> {
    fn clone(&self) -> Self {
        let proxy = self.proxy.lock().unwrap_or_else(|e| e.into_inner()).clone();
        Self {
            proxy: Mutex::new(proxy),
            wrap: self.wrap,
        }
    }
}

impl<E: 'static> TaoWindowPort<E> {
    pub fn new(proxy: EventLoopProxy<E>, wrap: fn(WindowCommand) -> E) -> Self {
        Self {
            proxy: Mutex::new(proxy),
            wrap,
        }
    }

    fn send(&self, cmd: WindowCommand) -> Result<(), WindowError> {
        let proxy = self.proxy.lock().map_err(|_| WindowError::Closed)?;
        proxy
            .send_event((self.wrap)(cmd))
            .map_err(|_| WindowError::Closed)
    }
}

#[async_trait]
impl<E: Send + 'static> WebViewPort for TaoWindowPort<E> {
    async fn open(
        &self,
        opts: WindowOpenOptions,
        allowed_hosts: Vec<String>,
        page_hosts: Vec<String>,
    ) -> Result<(), WindowError> {
        let (tx, rx) = oneshot::channel();
        self.send(WindowCommand::Open {
            opts: Box::new(opts),
            allowed_hosts,
            page_hosts,
            reply: tx,
        })?;
        rx.await.map_err(|_| WindowError::Closed)?
    }

    async fn navigate(&self, url: String, close_on: Option<CloseRules>) -> Result<(), WindowError> {
        let (tx, rx) = oneshot::channel();
        self.send(WindowCommand::Navigate {
            url,
            close_on: close_on.map(Box::new),
            reply: tx,
        })?;
        rx.await.map_err(|_| WindowError::Closed)?
    }

    async fn wait_event(
        &self,
        close_on: Option<CloseRules>,
        timeout_ms: u64,
    ) -> Result<WindowEvent, WindowError> {
        let (tx, rx) = oneshot::channel();
        self.send(WindowCommand::WaitEvent {
            close_on: close_on.map(Box::new),
            reply: tx,
        })?;
        let budget = Duration::from_millis(timeout_ms.clamp(100, 600_000));
        match tokio::time::timeout(budget, rx).await {
            Ok(Ok(event)) => Ok(event),
            Ok(Err(_)) => Ok(WindowEvent::new("user_closed", None)),
            Err(_) => Ok(WindowEvent::new("timeout", None)),
        }
    }

    async fn fetch(&self, req: FetchRequest) -> Result<FetchResponse, WindowError> {
        let (tx, rx) = oneshot::channel();
        let budget =
            Duration::from_millis(req.timeout_ms.unwrap_or(20_000).clamp(1_000, 60_000) + 2_000);
        self.send(WindowCommand::Fetch { req, reply: tx })?;
        match tokio::time::timeout(budget, rx).await {
            Ok(Ok(response)) => Ok(response),
            Ok(Err(_)) => Ok(FetchResponse {
                status: 0,
                headers: Vec::new(),
                body: String::new(),
                error: Some("window_closed".to_owned()),
            }),
            Err(_) => Ok(FetchResponse {
                status: 0,
                headers: Vec::new(),
                body: String::new(),
                error: Some("fetch_timeout".to_owned()),
            }),
        }
    }

    async fn manual_done(&self) -> Result<(), WindowError> {
        let (tx, rx) = oneshot::channel();
        self.send(WindowCommand::ManualDone { reply: tx })?;
        let _ = rx.await;
        Ok(())
    }

    async fn close(&self) -> Result<(), WindowError> {
        let (tx, rx) = oneshot::channel();
        self.send(WindowCommand::Close { reply: tx })?;
        let _ = rx.await;
        Ok(())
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

#[cfg(test)]
#[path = "window_tests.rs"]
mod tests;
