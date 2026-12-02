use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Manager, PhysicalSize, WebviewWindow};

use crate::main_window::MAIN;

const WATCH_INTERVAL: Duration = Duration::from_secs(1);

static PAGES_HIDDEN: AtomicBool = AtomicBool::new(false);
static MAIN_MINIMIZED: AtomicBool = AtomicBool::new(false);
static MAIN_PAGE_HIDDEN: AtomicBool = AtomicBool::new(false);

pub fn pages_hidden() -> bool {
    PAGES_HIDDEN.load(Ordering::Relaxed)
}

pub fn start_watch(app: &AppHandle) {
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut ticks = tokio::time::interval(WATCH_INTERVAL);
        ticks.tick().await;
        loop {
            ticks.tick().await;
            let target = handle.clone();
            let _ = handle.run_on_main_thread(move || {
                let shown = target.webview_windows().values().any(|window| {
                    window.is_visible().unwrap_or(true) && !window.is_minimized().unwrap_or(false)
                });
                PAGES_HIDDEN.store(!shown, Ordering::Relaxed);
                restore_stuck_main(&target);
            });
        }
    });
}

fn restore_stuck_main(app: &AppHandle) {
    if !MAIN_PAGE_HIDDEN.load(Ordering::Relaxed) {
        return;
    }
    let Some(window) = app.get_webview_window(MAIN) else {
        return;
    };
    if window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(true) {
        MAIN_MINIMIZED.store(false, Ordering::Relaxed);
        set_page_visible(&window, true);
    }
}

pub fn set_page_visible(window: &WebviewWindow, visible: bool) {
    if visible {
        PAGES_HIDDEN.store(false, Ordering::Relaxed);
    }
    if window.label() == MAIN {
        MAIN_PAGE_HIDDEN.store(!visible && cfg!(windows), Ordering::Relaxed);
    }
    #[cfg(windows)]
    {
        let webview: &tauri::Webview = window.as_ref();
        let _ = if visible {
            webview.show()
        } else {
            webview.hide()
        };
    }
    #[cfg(not(windows))]
    let _ = (window, visible);
}

pub fn set_window_page_visible(window: &tauri::Window, visible: bool) {
    if let Some(page) = window.get_webview_window(window.label()) {
        set_page_visible(&page, visible);
    }
}

pub fn follow_minimize(window: &tauri::Window, size: &PhysicalSize<u32>) {
    let minimized = size.width == 0 && size.height == 0;
    if MAIN_MINIMIZED.swap(minimized, Ordering::Relaxed) != minimized {
        set_window_page_visible(window, !minimized);
    }
}

pub fn restore_focused_main(window: &tauri::Window) {
    if MAIN_PAGE_HIDDEN.load(Ordering::Relaxed) && !window.is_minimized().unwrap_or(true) {
        MAIN_MINIMIZED.store(false, Ordering::Relaxed);
        set_window_page_visible(window, true);
    }
}
