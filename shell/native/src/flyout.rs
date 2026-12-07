use scd_host::Host;
use scd_opener::{NavigationPolicy, OpenerHandle};
use scd_tray::{Point, Screen};
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event_loop::EventLoopWindowTarget;
use tao::window::{Window, WindowBuilder, WindowId};
use wry::{WebContext, WebView};

#[cfg(target_os = "macos")]
use tao::platform::macos::WindowBuilderExtMacOS;
#[cfg(target_os = "linux")]
use tao::platform::unix::WindowBuilderExtUnix;
#[cfg(windows)]
use tao::platform::windows::WindowBuilderExtWindows;

use crate::{UserEvent, visibility, webview};

#[derive(Clone, Copy)]
pub struct FlyoutSpec<'a> {
    pub label: &'a str,
    pub title: &'a str,
    pub width: f64,
    pub height: f64,
    pub always_on_top: bool,
}

pub struct FlyoutWindow {
    pub label: &'static str,
    pub window: Window,
    pub webview: WebView,
}

impl FlyoutWindow {
    pub fn id(&self) -> WindowId {
        self.window.id()
    }
}

pub fn create(
    target: &EventLoopWindowTarget<UserEvent>,
    web_context: &mut WebContext,
    spec: FlyoutSpec<'static>,
    url: &str,
    opener: OpenerHandle,
    policy: NavigationPolicy,
) -> Option<FlyoutWindow> {
    let size = LogicalSize::new(spec.width, spec.height);
    let builder = WindowBuilder::new()
        .with_title(spec.title)
        .with_inner_size(size)
        .with_min_inner_size(size)
        .with_max_inner_size(size)
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top(spec.always_on_top)
        .with_resizable(false)
        .with_visible(false)
        .with_focused(false);
    #[cfg(target_os = "macos")]
    let builder = builder.with_has_shadow(false);
    #[cfg(windows)]
    let builder = builder
        .with_skip_taskbar(true)
        .with_undecorated_shadow(false);
    #[cfg(target_os = "linux")]
    let builder = builder.with_skip_taskbar(true);

    let window = match builder.build(target) {
        Ok(window) => window,
        Err(error) => {
            tracing::warn!(label = spec.label, %error, "failed to create flyout window");
            return None;
        }
    };
    let view = match webview::build_flyout_webview(&window, web_context, url, opener, policy) {
        Ok(view) => view,
        Err(error) => {
            tracing::warn!(label = spec.label, %error, "failed to create flyout webview");
            return None;
        }
    };
    Some(FlyoutWindow {
        label: spec.label,
        window,
        webview: view,
    })
}

pub fn screens(window: &Window) -> (Vec<Screen>, Option<usize>) {
    let monitors: Vec<_> = window.available_monitors().collect();
    let primary_pos = window
        .primary_monitor()
        .map(|monitor| (monitor.position(), monitor.size()));
    let mut primary_index = None;
    let mut list = Vec::with_capacity(monitors.len());
    for (index, monitor) in monitors.iter().enumerate() {
        let pos = monitor.position();
        let size = monitor.size();
        if primary_pos == Some((pos, size)) {
            primary_index = Some(index);
        }
        list.push(Screen {
            x: f64::from(pos.x),
            y: f64::from(pos.y),
            width: f64::from(size.width),
            height: f64::from(size.height),
            scale: monitor.scale_factor(),
        });
    }
    (list, primary_index)
}

pub fn show_at(flyout: &FlyoutWindow, host: &Host, point: Option<Point>, always_on_top: bool) {
    if always_on_top {
        flyout.window.set_always_on_top(true);
    }
    let _ = flyout.webview.set_visible(true);
    host.set_surface(visibility::surface_id(flyout.label), true);
    if let Some(pos) = point {
        flyout
            .window
            .set_outer_position(PhysicalPosition::new(pos.x, pos.y));
    }
    flyout.window.set_visible(true);
    flyout.window.set_focus();
}

pub fn hide_if_visible(flyout: &FlyoutWindow, host: &Host) -> bool {
    if flyout.window.is_visible() {
        flyout.window.set_visible(false);
        let _ = flyout.webview.set_visible(false);
        host.set_surface(visibility::surface_id(flyout.label), false);
        return true;
    }
    false
}

pub fn start_drag(flyout: &FlyoutWindow) {
    let _ = flyout.window.drag_window();
}

pub fn apply_dpr_zoom(flyout: &FlyoutWindow, dpr: f64) {
    let scale = flyout.window.scale_factor();
    let zoom = scd_boot::zoom::popover_zoom(scale, dpr).unwrap_or(1.0);
    let _ = flyout.webview.zoom(zoom);
}
