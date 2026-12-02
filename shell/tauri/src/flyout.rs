use scd_opener::{NavigationPolicy, OpenerHandle};
use scd_tray::{Point, Screen};
use tauri::webview::NewWindowResponse;
use tauri::{
    AppHandle, Manager, PhysicalPosition, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

use crate::visibility;

#[derive(Clone, Copy)]
pub struct FlyoutSpec<'a> {
    pub label: &'a str,
    pub title: &'a str,
    pub width: f64,
    pub height: f64,
    pub always_on_top: bool,
}

pub fn get_or_create(
    app: &AppHandle,
    spec: FlyoutSpec<'_>,
    url: Url,
    opener: OpenerHandle,
    policy: NavigationPolicy,
) -> Option<WebviewWindow> {
    if let Some(window) = app.get_webview_window(spec.label) {
        return Some(window);
    }
    let popup_opener = opener.clone();
    let popup_policy = policy.clone();
    match WebviewWindowBuilder::new(app, spec.label, WebviewUrl::External(url))
        .title(spec.title)
        .inner_size(spec.width, spec.height)
        .decorations(false)
        .transparent(true)
        .always_on_top(spec.always_on_top)
        .skip_taskbar(true)
        .resizable(false)
        .min_inner_size(spec.width, spec.height)
        .max_inner_size(spec.width, spec.height)
        .shadow(false)
        .visible(false)
        .focused(false)
        .on_navigation(move |nav_url| opener.handle_navigation(&policy, nav_url.as_str()))
        .on_new_window(move |nav_url, _| {
            popup_opener.handle_new_window(&popup_policy, nav_url.as_str());
            NewWindowResponse::Deny
        })
        .build()
    {
        Ok(window) => Some(window),
        Err(error) => {
            tracing::warn!(label = spec.label, %error, "failed to create flyout window");
            None
        }
    }
}

pub fn screens(window: &WebviewWindow) -> (Vec<Screen>, Option<usize>) {
    let monitors = window.available_monitors().unwrap_or_default();
    let primary_pos = window
        .primary_monitor()
        .ok()
        .flatten()
        .map(|monitor| (*monitor.position(), *monitor.size()));
    let mut primary_index = None;
    let mut list = Vec::with_capacity(monitors.len());
    for (index, monitor) in monitors.iter().enumerate() {
        let pos = *monitor.position();
        let size = *monitor.size();
        if primary_pos == Some((pos, size)) {
            primary_index = Some(index);
        }
        list.push(Screen {
            x: pos.x as f64,
            y: pos.y as f64,
            width: size.width as f64,
            height: size.height as f64,
            scale: monitor.scale_factor(),
        });
    }
    (list, primary_index)
}

pub fn show_at(window: &WebviewWindow, point: Option<Point>, always_on_top: bool) {
    if always_on_top {
        let _ = window.set_always_on_top(true);
    }
    visibility::set_page_visible(window, true);
    if let Some(pos) = point {
        let _ = window.set_position(PhysicalPosition::new(pos.x, pos.y));
    }
    let _ = window.show();
    let _ = window.set_focus();
}

pub fn hide_if_visible(app: &AppHandle, label: &str) -> bool {
    if let Some(window) = app.get_webview_window(label)
        && window.is_visible().unwrap_or(false)
    {
        let _ = window.hide();
        visibility::set_page_visible(&window, false);
        return true;
    }
    false
}

pub fn start_drag(app: &AppHandle, label: &str) {
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.start_dragging();
    }
}

pub fn apply_dpr_zoom(window: &WebviewWindow, dpr: f64) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let zoom = scd_boot::zoom::popover_zoom(scale, dpr).unwrap_or(1.0);
    let _ = window.set_zoom(zoom);
}
