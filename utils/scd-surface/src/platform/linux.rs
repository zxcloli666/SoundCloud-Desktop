use std::sync::{Arc, Mutex};
use std::time::Instant;

use accesskit_unix::Adapter;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
use scd_paint::Rect;
use tao::window::Window;

use crate::a11y::{A11yShared, CallbackActionHandler, NoopDeactivation, SharedActivation};
use crate::platform::linux_wayland::WaylandSurface;
use crate::platform::linux_x11::X11Surface;
use crate::types::{
    A11yAction, SurfaceCapabilities, SurfaceConfig, SurfaceError, SurfaceEventSink, WindowMaterial,
    WindowMode,
};

enum Backend {
    X11(Box<X11Surface>),
    Wayland(Box<WaylandSurface>),
}

pub(crate) struct PlatformSurface {
    backend: Backend,
    a11y: Adapter,
    always_on_top: bool,
}

impl PlatformSurface {
    pub(crate) fn new(
        window: &Window,
        config: &SurfaceConfig,
        sink: SurfaceEventSink,
        shared_a11y: Arc<Mutex<A11yShared>>,
        on_a11y: Arc<dyn Fn(A11yAction) + Send + Sync>,
    ) -> Result<Self, SurfaceError> {
        let win_handle = window
            .window_handle()
            .map_err(|e| SurfaceError::WindowCreate(e.to_string()))?;
        let disp_handle = window
            .display_handle()
            .map_err(|e| SurfaceError::WindowCreate(e.to_string()))?;

        let mut backend = match (disp_handle.as_raw(), win_handle.as_raw()) {
            (RawDisplayHandle::Xlib(d), RawWindowHandle::Xlib(h)) => Backend::X11(Box::new(
                X11Surface::new(h.window as u32, d.display.map(|p| p.as_ptr()), sink)?,
            )),
            (_, RawWindowHandle::Xlib(h)) => {
                Backend::X11(Box::new(X11Surface::new(h.window as u32, None, sink)?))
            }
            (_, RawWindowHandle::Xcb(h)) => {
                Backend::X11(Box::new(X11Surface::new(h.window.get(), None, sink)?))
            }
            (RawDisplayHandle::Wayland(d), RawWindowHandle::Wayland(w)) => {
                Backend::Wayland(Box::new(WaylandSurface::new(
                    d.display.as_ptr(),
                    w.surface.as_ptr(),
                    config.width.round().max(1.0) as u32,
                    config.height.round().max(1.0) as u32,
                    config.visible,
                    sink,
                )?))
            }
            _ => {
                return Err(SurfaceError::WindowCreate(
                    "unsupported Linux window handle".into(),
                ));
            }
        };

        let a11y = Adapter::new(
            SharedActivation {
                shared: Arc::clone(&shared_a11y),
            },
            CallbackActionHandler {
                shared: shared_a11y,
                on_action: on_a11y,
            },
            NoopDeactivation,
        );

        match &mut backend {
            Backend::X11(x) => {
                if config.skip_taskbar {
                    x.set_skip_taskbar(true)?;
                }
                x.set_material(config.material)?;
                if config.click_through {
                    x.set_click_through(true)?;
                }
                if config.always_on_top {
                    x.set_always_on_top(true)?;
                }
                if config.mode == WindowMode::OverlayNoFocus {
                    x.set_mode(WindowMode::OverlayNoFocus)?;
                }
            }
            Backend::Wayland(w) => {
                if let Some((px, py)) = config.position {
                    w.set_position(px.round() as i32, py.round() as i32);
                }
                w.set_material(config.material)?;
                if config.click_through {
                    w.set_click_through(true)?;
                }
                if config.mode == WindowMode::OverlayNoFocus {
                    w.set_mode(WindowMode::OverlayNoFocus)?;
                    window.set_visible(false);
                }
            }
        }

        Ok(Self {
            backend,
            a11y,
            always_on_top: config.always_on_top,
        })
    }

    pub(crate) fn present(
        &mut self,
        rgba_premul: &[u8],
        width: u32,
        height: u32,
        scale: f64,
        damage: Option<Rect>,
    ) -> Result<usize, SurfaceError> {
        match &mut self.backend {
            Backend::X11(x) => x.present(rgba_premul, width, height, scale, damage),
            Backend::Wayland(w) => w.present(rgba_premul, width, height, scale, damage),
        }
    }

    pub(crate) fn set_frame_pacing(
        &mut self,
        next_deadline: Option<Instant>,
        _max_fps: Option<f32>,
    ) {
        match &mut self.backend {
            Backend::X11(x) => x.set_frame_pacing(next_deadline),
            Backend::Wayland(w) => w.set_frame_pacing(next_deadline),
        }
    }

    pub(crate) fn poll_frame_tick(&mut self) -> bool {
        match &mut self.backend {
            Backend::X11(_) => true,
            Backend::Wayland(w) => w.poll_frame_tick(),
        }
    }

    pub(crate) fn frame_callback_count(&self) -> u64 {
        match &self.backend {
            Backend::X11(_) => 0,
            Backend::Wayland(w) => w.frame_callback_count(),
        }
    }

    pub(crate) fn update_accessibility(&mut self, update: accesskit::TreeUpdate) {
        self.a11y.update_if_active(|| update);
    }

    pub(crate) fn set_mode(&mut self, mode: WindowMode) -> Result<(), SurfaceError> {
        match &mut self.backend {
            Backend::X11(x) => x.set_mode(mode),
            Backend::Wayland(w) => w.set_mode(mode),
        }
    }

    pub(crate) fn set_always_on_top(&mut self, enabled: bool) -> Result<(), SurfaceError> {
        self.always_on_top = enabled;
        match &mut self.backend {
            Backend::X11(x) => x.set_always_on_top(enabled),
            Backend::Wayland(_) => Ok(()),
        }
    }

    pub(crate) fn reassert_topmost(&self, window: &Window, mode: WindowMode) {
        match &self.backend {
            Backend::X11(x) => {
                let topmost = self.always_on_top || mode == WindowMode::OverlayNoFocus;
                if topmost && window.is_visible() {
                    window.set_always_on_top(true);
                    window.set_visible_on_all_workspaces(true);
                    let _ = x.reassert_topmost();
                }
            }
            Backend::Wayland(_) => {}
        }
    }

    pub(crate) fn set_click_through(&mut self, enabled: bool) -> Result<(), SurfaceError> {
        match &mut self.backend {
            Backend::X11(x) => x.set_click_through(enabled),
            Backend::Wayland(w) => w.set_click_through(enabled),
        }
    }

    pub(crate) fn set_material(&mut self, material: WindowMaterial) -> Result<(), SurfaceError> {
        match &mut self.backend {
            Backend::X11(x) => x.set_material(material),
            Backend::Wayland(w) => w.set_material(material),
        }
    }

    pub(crate) fn set_skip_taskbar(&mut self, skip: bool) {
        if let Backend::X11(x) = &mut self.backend {
            let _ = x.set_skip_taskbar(skip);
        }
    }

    pub(crate) fn set_position(&mut self, x: f64, y: f64) {
        if let Backend::Wayland(w) = &mut self.backend {
            w.set_position(x.round() as i32, y.round() as i32);
        }
    }

    pub(crate) fn set_size(&mut self, width: f64, height: f64) {
        match &mut self.backend {
            Backend::X11(x) => x.mark_needs_full_present(),
            Backend::Wayland(w) => {
                w.set_size(
                    width.round().max(1.0) as u32,
                    height.round().max(1.0) as u32,
                );
            }
        }
    }

    pub(crate) fn set_visible(&mut self, visible: bool) {
        match &mut self.backend {
            Backend::X11(x) => x.mark_needs_full_present(),
            Backend::Wayland(w) => w.set_visible(visible),
        }
    }

    pub(crate) fn on_redraw_requested(&mut self, window: &Window) {
        if let Backend::Wayland(w) = &mut self.backend {
            w.sync_gtk_surface(window);
        }
    }

    pub(crate) fn sync_gtk_mode(&self, window: &Window, mode: WindowMode) {
        match &self.backend {
            Backend::X11(_) => {
                let overlay = mode == WindowMode::OverlayNoFocus;
                let topmost = overlay || self.always_on_top;
                window.set_always_on_top(topmost);
                window.set_visible_on_all_workspaces(topmost);
                window.set_focusable(!overlay);
            }
            Backend::Wayland(w) => {
                if w.uses_overlay(mode) {
                    window.set_visible(false);
                } else if w.is_visible() {
                    window.set_visible(true);
                }
            }
        }
    }

    pub(crate) fn sync_gtk_window(&self, window: &Window, mode: WindowMode, visible: bool) {
        match &self.backend {
            Backend::X11(_) => {
                let overlay = mode == WindowMode::OverlayNoFocus;
                let topmost = overlay || self.always_on_top;
                window.set_focusable(!overlay);
                if visible {
                    window.set_always_on_top(topmost);
                    window.set_visible_on_all_workspaces(topmost);
                }
                window.set_visible(visible);
                if visible {
                    window.set_always_on_top(topmost);
                    window.set_visible_on_all_workspaces(topmost);
                }
            }
            Backend::Wayland(w) => {
                window.set_visible(visible && !w.uses_overlay(mode));
            }
        }
    }

    pub(crate) fn capabilities(&self) -> SurfaceCapabilities {
        match &self.backend {
            Backend::X11(x) => x.capabilities(),
            Backend::Wayland(w) => w.capabilities(),
        }
    }
}
