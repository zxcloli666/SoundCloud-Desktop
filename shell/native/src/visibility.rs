use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use scd_host::Host;
use scd_tray::{POPOVER_LABEL, TRAY_MENU_LABEL};
use tao::dpi::PhysicalSize;
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use tokio::runtime::Handle;
use wry::WebView;

use crate::UserEvent;
use crate::config::MAIN_LABEL;

const MINIMIZE_SETTLE: Duration = Duration::from_millis(400);
const MINIMIZE_GRACE: Duration = Duration::from_millis(700);

pub struct VisibilityState {
    main_minimized: AtomicBool,
    main_page_hidden: AtomicBool,
    blur_gen: AtomicU64,
    minimized_at: Mutex<Option<Instant>>,
}

impl Default for VisibilityState {
    fn default() -> Self {
        Self::new()
    }
}

impl VisibilityState {
    pub fn new() -> Self {
        Self {
            main_minimized: AtomicBool::new(false),
            main_page_hidden: AtomicBool::new(false),
            blur_gen: AtomicU64::new(0),
            minimized_at: Mutex::new(None),
        }
    }

    pub fn is_minimized(&self) -> bool {
        self.main_minimized.load(Ordering::Relaxed)
    }

    pub fn set_main_visible(&self, webview: Option<&WebView>, host: &Host, visible: bool) {
        self.main_page_hidden.store(!visible, Ordering::Relaxed);
        if visible {
            self.main_minimized.store(false, Ordering::Relaxed);
            *self.minimized_at.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        if let Some(webview) = webview {
            let _ = webview.set_visible(visible);
        }
        host.set_surface(MAIN_LABEL, visible);
    }

    pub fn mark_main_minimized(&self, webview: Option<&WebView>, host: &Host) {
        self.main_minimized.store(true, Ordering::Relaxed);
        *self.minimized_at.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
        self.set_main_visible(webview, host, false);
    }

    pub fn mark_main_minimized_keep_view(&self, host: &Host) {
        self.main_minimized.store(true, Ordering::Relaxed);
        self.main_page_hidden.store(true, Ordering::Relaxed);
        *self.minimized_at.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
        host.set_surface(MAIN_LABEL, false);
    }

    pub fn hide_webview_if_minimized(&self, webview: Option<&WebView>) {
        if self.main_minimized.load(Ordering::Relaxed)
            && let Some(view) = webview
        {
            let _ = view.set_visible(false);
        }
    }

    pub fn sync_main(
        &self,
        window: &Window,
        webview: Option<&WebView>,
        host: &Host,
        size: Option<&PhysicalSize<u32>>,
    ) {
        let zero_size = size.is_some_and(|s| s.width == 0 && s.height == 0);
        let in_grace = self
            .minimized_at
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_some_and(|at| at.elapsed() < MINIMIZE_GRACE);
        let minimized = zero_size || window.is_minimized() || in_grace;
        let visible = window.is_visible() && !minimized && webview.is_some();
        let prev_min = self.main_minimized.swap(minimized, Ordering::Relaxed);
        let was_hidden = self.main_page_hidden.load(Ordering::Relaxed);
        if minimized || !visible {
            if !prev_min || !was_hidden {
                self.set_main_visible(webview, host, false);
            }
        } else if prev_min || was_hidden {
            self.set_main_visible(webview, host, true);
        }
    }

    pub fn on_main_focus(
        &self,
        window: &Window,
        webview: Option<&WebView>,
        host: &Host,
        focused: bool,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        let seq = self.blur_gen.fetch_add(1, Ordering::Relaxed) + 1;
        if focused {
            *self.minimized_at.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        self.sync_main(window, webview, host, None);
        if focused || self.main_page_hidden.load(Ordering::Relaxed) {
            return;
        }
        let proxy = proxy.clone();
        runtime.spawn(async move {
            tokio::time::sleep(MINIMIZE_SETTLE).await;
            let _ = proxy.send_event(UserEvent::BlurSettle(seq));
        });
    }

    pub fn on_blur_settle(
        &self,
        seq: u64,
        window: &Window,
        webview: Option<&WebView>,
        host: &Host,
    ) -> bool {
        if self.blur_gen.load(Ordering::Relaxed) != seq {
            return false;
        }
        let minimized = window.is_minimized();
        let visible = window.is_visible() && !minimized && webview.is_some();
        if minimized || !visible {
            self.main_minimized.store(minimized, Ordering::Relaxed);
            self.set_main_visible(webview, host, false);
            return true;
        }
        false
    }
}

pub fn surface_id(label: &str) -> &str {
    match label {
        POPOVER_LABEL => "popover",
        TRAY_MENU_LABEL => "tray-menu",
        other => other,
    }
}

pub fn pages_hidden(host: &Host) -> bool {
    !host.app().drawing()
}
