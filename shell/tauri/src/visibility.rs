use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use scd_host::Host;
use scd_tray::{POPOVER_LABEL, TRAY_MENU_LABEL};
use tauri::{AppHandle, Manager, PhysicalSize, WebviewWindow};

use crate::main_window::{self, MAIN};

const MINIMIZE_SETTLE: Duration = Duration::from_millis(400);

static MAIN_MINIMIZED: AtomicBool = AtomicBool::new(false);
static MAIN_PAGE_HIDDEN: AtomicBool = AtomicBool::new(false);
static BLUR_GEN: AtomicU64 = AtomicU64::new(0);

pub fn surface_id(label: &str) -> &str {
    match label {
        POPOVER_LABEL => "popover",
        TRAY_MENU_LABEL => "tray-menu",
        other => other,
    }
}

pub fn pages_hidden(app: &AppHandle) -> bool {
    app.try_state::<Host>()
        .is_some_and(|host| !host.app().drawing())
}

pub fn set_page_visible(window: &WebviewWindow, visible: bool) {
    let label = window.label();
    if label == MAIN {
        MAIN_PAGE_HIDDEN.store(!visible, Ordering::Relaxed);
        if visible {
            MAIN_MINIMIZED.store(false, Ordering::Relaxed);
        }
    }
    let webview: &tauri::Webview = window.as_ref();
    let _ = if visible {
        webview.show()
    } else {
        webview.hide()
    };
    if let Some(host) = window.app_handle().try_state::<Host>() {
        host.set_surface(surface_id(label), visible);
    }
}

pub fn set_window_page_visible(window: &tauri::Window, visible: bool) {
    if let Some(page) = window.get_webview_window(window.label()) {
        set_page_visible(&page, visible);
    }
}

pub fn sync_main(window: &tauri::Window, size: Option<&PhysicalSize<u32>>) {
    let zero_size = size.is_some_and(|s| s.width == 0 && s.height == 0);
    let minimized = zero_size || window.is_minimized().unwrap_or(false);
    let visible = window.is_visible().unwrap_or(false) && !minimized;
    let prev_min = MAIN_MINIMIZED.swap(minimized, Ordering::Relaxed);
    let was_hidden = MAIN_PAGE_HIDDEN.load(Ordering::Relaxed);
    if minimized || !visible {
        if !prev_min || !was_hidden {
            set_window_page_visible(window, false);
        }
    } else if prev_min || was_hidden {
        set_window_page_visible(window, true);
    }
}

pub fn on_main_focus(window: &tauri::Window, focused: bool) {
    let seq = BLUR_GEN.fetch_add(1, Ordering::Relaxed) + 1;
    sync_main(window, None);
    if focused || MAIN_PAGE_HIDDEN.load(Ordering::Relaxed) {
        return;
    }
    let handle = window.app_handle().clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(MINIMIZE_SETTLE).await;
        if BLUR_GEN.load(Ordering::Relaxed) != seq {
            return;
        }
        let target = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            if BLUR_GEN.load(Ordering::Relaxed) != seq {
                return;
            }
            if let Some(win) = target.get_webview_window(MAIN) {
                let minimized = win.is_minimized().unwrap_or(false);
                let visible = win.is_visible().unwrap_or(false) && !minimized;
                if minimized || !visible {
                    MAIN_MINIMIZED.store(minimized, Ordering::Relaxed);
                    set_page_visible(&win, false);
                    main_window::report(&target);
                }
            }
        });
    });
}
