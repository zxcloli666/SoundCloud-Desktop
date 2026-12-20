use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};
use tao::window::{Window, WindowBuilder};
use tokio::sync::oneshot;
use wry::{NewWindowResponse, WebContext, WebView, WebViewBuilder};

#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
#[cfg(target_os = "linux")]
use wry::WebViewBuilderExtUnix;

use super::ipc::{handle_ipc, handle_navigation, handle_page_load};
use super::port::{WebViewPort, WindowCommand, WindowError, WindowShared};
use super::stealth;
use crate::guard::{FetchRequest, FetchResponse};
use crate::rules::{CloseRules, WindowEvent, WindowOpenOptions};

const DEFAULT_TITLE: &str = "SoundCloud Sync";
const MIN_WIDTH: f64 = 360.0;
const MIN_HEIGHT: f64 = 480.0;

pub(super) fn make_web_context(data_dir: Option<PathBuf>) -> WebContext {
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

pub(super) fn attach_webview(builder: WebViewBuilder<'_>, window: &Window) -> wry::Result<WebView> {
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

pub(super) fn center_window(window: &Window) {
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

pub(super) fn create_tao_window<E: 'static>(
    target: &EventLoopWindowTarget<E>,
    web_context: &mut WebContext,
    opts: &WindowOpenOptions,
    bridge_js: &str,
    shared: Arc<Mutex<WindowShared>>,
) -> Result<(Window, WebView), WindowError> {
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

    let nav_shared = Arc::clone(&shared);
    let load_shared = Arc::clone(&shared);
    let ipc_shared = Arc::clone(&shared);

    let mut builder = WebViewBuilder::new_with_web_context(web_context)
        .with_url(opts.url.as_str())
        .with_visible(true)
        .with_focused(opts.visible)
        .with_autoplay(false)
        .with_devtools(cfg!(debug_assertions))
        .with_initialization_script_for_main_only(bridge_js, false)
        .with_ipc_handler(move |request| {
            handle_ipc(&ipc_shared, request.body());
        })
        .with_navigation_handler(move |raw| handle_navigation(&nav_shared, &raw))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_on_page_load_handler(move |event, loaded_url| {
            handle_page_load(&load_shared, event, loaded_url);
        });
    if let Some(ua) = stealth::platform_user_agent() {
        builder = builder.with_user_agent(ua);
    }

    let webview = attach_webview(builder, &window)
        .map_err(|error| WindowError::Platform(error.to_string()))?;
    Ok((window, webview))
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
