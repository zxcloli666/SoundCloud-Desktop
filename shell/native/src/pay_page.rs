use std::sync::atomic::{AtomicU64, Ordering};

use async_trait::async_trait;
#[cfg(target_os = "linux")]
use sc_app_icon::IconRgba;
use sc_pay::{PayPageJudge, PayWindow, PayWindowEnd};
use scd_host::Host;
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event::WindowEvent;
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};
#[cfg(windows)]
use tao::platform::windows::WindowExtWindows;
use tao::window::{Window, WindowBuilder, WindowId};
use tokio::runtime::Handle;
use url::Url;
use wry::{NewWindowResponse, PageLoadEvent, WebView, WebViewBuilder};

use crate::pay_visit::{OpenPayRequest, Visit};
use crate::{UserEvent, icons, webview};

const TITLE: &str = "SoundCloud Desktop";
const SIZE: (f64, f64) = (480.0, 760.0);
const MIN_SIZE: (f64, f64) = (360.0, 520.0);

struct ActivePay {
    id: u64,
    window: Window,
    _webview: WebView,
    visit: Visit,
    #[cfg(windows)]
    hwnd: isize,
}

#[derive(Default)]
pub struct PayPageState {
    active: Option<ActivePay>,
}

impl PayPageState {
    pub fn owns(&self, id: WindowId) -> bool {
        self.active.as_ref().is_some_and(|a| a.window.id() == id)
    }

    pub fn open(
        &mut self,
        target: &EventLoopWindowTarget<UserEvent>,
        host: &Host,
        request: OpenPayRequest,
        runtime: &Handle,
    ) {
        self.close(None, host);
        let mut win_builder = WindowBuilder::new()
            .with_title(TITLE)
            .with_inner_size(LogicalSize::new(SIZE.0, SIZE.1))
            .with_min_inner_size(LogicalSize::new(MIN_SIZE.0, MIN_SIZE.1))
            .with_focused(true);
        if let Some(icon) = icons::from_rgba(host.app_icon().icon_rgba(icons::WINDOW_ICON_SIZE)) {
            win_builder = win_builder.with_window_icon(Some(icon));
        }
        let window = match win_builder.build(target) {
            Ok(window) => window,
            Err(error) => {
                tracing::warn!(%error, "[PayPage] window failed");
                request.visit.end(PayWindowEnd::Failed);
                return;
            }
        };
        #[cfg(windows)]
        let hwnd = {
            let hwnd = window.hwnd();
            if hwnd != 0 {
                host.attach_window_icon(hwnd);
            }
            hwnd
        };
        center_window(&window);

        let gate = request.visit.clone();
        let loads = request.visit.clone();
        let rt = runtime.clone();
        let builder = WebViewBuilder::new()
            .with_url(request.url.as_str())
            .with_incognito(true)
            .with_focused(true)
            .with_devtools(cfg!(debug_assertions))
            .with_navigation_handler(move |raw| match Url::parse(&raw) {
                Ok(parsed) => gate.navigates(&parsed),
                Err(_) => false,
            })
            .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
            .with_on_page_load_handler(move |event, loaded_url| {
                if matches!(event, PageLoadEvent::Started) {
                    rt.spawn(loads.clone().loaded(loaded_url));
                }
            });

        let view = match webview::attach_standard(builder, &window) {
            Ok(view) => view,
            Err(error) => {
                #[cfg(windows)]
                if hwnd != 0 {
                    host.detach_window_icon(hwnd);
                }
                tracing::warn!(%error, "[PayPage] webview failed");
                request.visit.end(PayWindowEnd::Failed);
                return;
            }
        };
        self.active = Some(ActivePay {
            id: request.id,
            window,
            _webview: view,
            visit: request.visit,
            #[cfg(windows)]
            hwnd,
        });
    }

    pub fn close(&mut self, expected_id: Option<u64>, host: &Host) {
        if let Some(expected) = expected_id
            && self.active.as_ref().is_some_and(|a| a.id != expected)
        {
            return;
        }
        if let Some(active) = self.active.take() {
            #[cfg(windows)]
            if active.hwnd != 0 {
                host.detach_window_icon(active.hwnd);
            }
            #[cfg(not(windows))]
            let _ = host;
            active.visit.end(PayWindowEnd::Closed);
        }
    }

    pub fn handle_window_event(&mut self, event: &WindowEvent<'_>, host: &Host) {
        if matches!(event, WindowEvent::CloseRequested | WindowEvent::Destroyed) {
            self.close(None, host);
        }
    }

    #[cfg(target_os = "linux")]
    pub fn set_icon(&self, icon: IconRgba) {
        if let Some(active) = &self.active
            && let Some(native) = icons::from_rgba(icon)
        {
            active.window.set_window_icon(Some(native));
        }
    }
}

fn center_window(window: &Window) {
    let Some(monitor) = window
        .current_monitor()
        .or_else(|| window.primary_monitor())
    else {
        return;
    };
    let mon_pos = monitor.position();
    let mon_size = monitor.size();
    let win_size = window.outer_size();
    let x = mon_pos.x + (mon_size.width as i32 - win_size.width as i32) / 2;
    let y = mon_pos.y + (mon_size.height as i32 - win_size.height as i32) / 2;
    window.set_outer_position(PhysicalPosition::new(x, y));
}

struct CloseOnDrop {
    proxy: EventLoopProxy<UserEvent>,
    id: u64,
}

impl Drop for CloseOnDrop {
    fn drop(&mut self) {
        let _ = self
            .proxy
            .send_event(UserEvent::ClosePayPage(Some(self.id)));
    }
}

pub struct PayPage {
    proxy: EventLoopProxy<UserEvent>,
    opened: AtomicU64,
}

impl PayPage {
    pub fn new(proxy: EventLoopProxy<UserEvent>) -> Self {
        Self {
            proxy,
            opened: AtomicU64::new(0),
        }
    }
}

#[async_trait]
impl PayWindow for PayPage {
    async fn open(&self, url: String, judge: PayPageJudge) -> PayWindowEnd {
        let Ok(page) = Url::parse(&url) else {
            return PayWindowEnd::Failed;
        };
        let id = self.opened.fetch_add(1, Ordering::Relaxed) + 1;
        let (visit, ended) = Visit::new(judge);
        if self
            .proxy
            .send_event(UserEvent::OpenPayPage(OpenPayRequest {
                id,
                url: page,
                visit,
            }))
            .is_err()
        {
            return PayWindowEnd::Failed;
        }
        let _guard = CloseOnDrop {
            proxy: self.proxy.clone(),
            id,
        };
        ended.await.unwrap_or(PayWindowEnd::Closed)
    }

    fn close(&self) {
        let _ = self.proxy.send_event(UserEvent::ClosePayPage(None));
    }
}
