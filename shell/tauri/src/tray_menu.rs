use scd_host::Host;
use scd_tray::TrayAnchor;
use tauri::{AppHandle, Manager, Window, WindowEvent};

#[cfg(any(target_os = "macos", target_os = "windows"))]
use scd_tray::{TRAY_MENU_INITIAL_HEIGHT, TRAY_MENU_LABEL, tray_menu_width};
#[cfg(any(target_os = "macos", target_os = "windows"))]
use tauri::{Url, WebviewWindow};

#[cfg(any(target_os = "macos", target_os = "windows"))]
use crate::flyout::{self, FlyoutSpec};

#[cfg(any(target_os = "macos", target_os = "windows"))]
const SPEC: FlyoutSpec<'static> = FlyoutSpec {
    label: TRAY_MENU_LABEL,
    title: "Tray Menu",
    width: tray_menu_width(),
    height: TRAY_MENU_INITIAL_HEIGHT,
    always_on_top: true,
};

pub fn prepare(app: &AppHandle, host: &Host) {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    {
        let _ = ensure_attached(app, host);
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = (app, host);
}

pub fn toggle(app: &AppHandle, anchor: TrayAnchor) {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            let Some(host) = handle.try_state::<Host>() else {
                return;
            };
            if ensure_attached(&handle, &host).is_some() {
                host.tray().toggle_menu_window(anchor);
            }
        });
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = (app, anchor);
}

pub fn hide(app: &AppHandle) {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Some(host) = handle.try_state::<Host>() {
                host.tray().hide_menu_window();
            }
        });
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = app;
}

pub fn handle_window_event(window: &Window, event: &WindowEvent) {
    match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide(window.app_handle());
        }
        WindowEvent::Destroyed => {
            if let Some(host) = window.app_handle().try_state::<Host>() {
                host.drop_surface("tray-menu");
            }
        }
        _ => {}
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn ensure_attached(app: &AppHandle, host: &Host) -> Option<WebviewWindow> {
    if let Some(window) = app.get_webview_window(TRAY_MENU_LABEL) {
        return Some(window);
    }
    let mut url = host.issue_tray_menu_url().parse::<Url>().ok()?;
    url.set_query(Some("surface=tray-menu"));
    host.set_surface("tray-menu", false);
    let window = flyout::get_or_create(app, SPEC, url, host.opener(), host.navigation_policy())?;
    attach_handle(&window, host);
    Some(window)
}

#[cfg(target_os = "macos")]
fn attach_handle(window: &WebviewWindow, host: &Host) {
    if let Ok(ns_window) = window.ns_window() {
        host.attach_tray_menu(ns_window as isize);
    }
}

#[cfg(windows)]
fn attach_handle(window: &WebviewWindow, host: &Host) {
    if let Ok(hwnd) = window.hwnd() {
        host.attach_tray_menu(hwnd.0 as isize);
    }
}
