use std::ffi::c_void;
use std::ptr;
use std::time::Instant;

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tao::window::Window;
use wayland_backend::sys::client::Backend;
use wayland_client::protocol::wl_surface;
use wayland_client::{Connection, EventQueue};
use wayland_protocols_plasma::blur::client::org_kde_kwin_blur;

use crate::dirty::PixelRect;
use crate::pacer::TimerPacer;
use crate::platform::linux_wayland_helpers::{
    OverlayPair, SubsurfacePair, destroy_overlay, wayland_capabilities,
};
use crate::platform::linux_wayland_shm::{RegistryState, ShmSlot};
use crate::types::{
    SurfaceCapabilities, SurfaceError, SurfaceEventSink, WindowMaterial, WindowMode,
};

pub(crate) struct WaylandSurface {
    pub(super) conn: Connection,
    pub(super) queue: EventQueue<RegistryState>,
    pub(super) state: RegistryState,
    pub(super) parent_ptr: *mut c_void,
    pub(super) parent_surface: Option<wl_surface::WlSurface>,
    pub(super) normal_sub: Option<SubsurfacePair>,
    pub(super) overlay_surface: Option<OverlayPair>,
    pub(super) blur: Option<org_kde_kwin_blur::OrgKdeKwinBlur>,
    pub(super) slots: [Option<ShmSlot>; 2],
    pub(super) last_slot: usize,
    pub(super) prev_damage: Option<PixelRect>,
    pub(super) needs_full_damage: bool,
    pub(super) pacer: TimerPacer,
    pub(super) pacing_deadline: Option<Instant>,
    pub(super) frame_sent_at: Instant,
    pub(super) mode: WindowMode,
    pub(super) material: WindowMaterial,
    pub(super) click_through: bool,
    pub(super) visible: bool,
    pub(super) awaiting_gtk_map: bool,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) pos_x: i32,
    pub(super) pos_y: i32,
}

impl WaylandSurface {
    pub(crate) fn new(
        display_ptr: *mut c_void,
        surface_ptr: *mut c_void,
        width: u32,
        height: u32,
        visible: bool,
        sink: SurfaceEventSink,
    ) -> Result<Self, SurfaceError> {
        let backend = unsafe { Backend::from_foreign_display(display_ptr.cast()) };
        let conn = Connection::from_backend(backend);
        let mut queue = conn.new_event_queue::<RegistryState>();
        let qh = queue.handle();
        let _registry = conn.display().get_registry(&qh, ());
        let mut state = RegistryState::default();
        queue
            .roundtrip(&mut state)
            .map_err(|e| SurfaceError::Platform(format!("Wayland roundtrip failed: {e}")))?;

        let mut this = Self {
            conn,
            queue,
            state,
            parent_ptr: ptr::null_mut(),
            parent_surface: None,
            normal_sub: None,
            overlay_surface: None,
            blur: None,
            slots: [None, None],
            last_slot: 1,
            prev_damage: None,
            needs_full_damage: true,
            pacer: TimerPacer::new(sink),
            pacing_deadline: None,
            frame_sent_at: Instant::now(),
            mode: WindowMode::Normal,
            material: WindowMaterial::None,
            click_through: false,
            visible,
            awaiting_gtk_map: !visible,
            width: width.max(1),
            height: height.max(1),
            pos_x: 0,
            pos_y: 0,
        };
        if visible {
            this.attach_parent_ptr(surface_ptr);
        }
        Ok(this)
    }

    pub(crate) fn uses_overlay(&self, mode: WindowMode) -> bool {
        mode == WindowMode::OverlayNoFocus && self.state.layer_shell.is_some()
    }

    pub(crate) fn is_visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn sync_gtk_surface(&mut self, window: &Window) {
        if !self.visible || self.uses_overlay(self.mode) || !window.is_visible() {
            return;
        }
        self.awaiting_gtk_map = false;
        let Ok(handle) = window.window_handle() else {
            return;
        };
        let RawWindowHandle::Wayland(wh) = handle.as_raw() else {
            return;
        };
        let ptr = wh.surface.as_ptr();
        if ptr == self.parent_ptr && self.normal_sub.is_some() {
            return;
        }
        self.attach_parent_ptr(ptr);
    }

    pub(crate) fn set_mode(&mut self, mode: WindowMode) -> Result<(), SurfaceError> {
        if self.mode == mode {
            return Ok(());
        }
        if matches!(mode, WindowMode::OverlayNoFocus) {
            if self.state.layer_shell.is_none() {
                return Err(SurfaceError::UnsupportedMode {
                    mode,
                    reason: "compositor lacks zwlr_layer_shell_v1 (GNOME Wayland)".into(),
                });
            }
            self.clear_normal_sub();
            self.mode = mode;
            if self.visible {
                self.ensure_overlay()?;
            }
        } else {
            destroy_overlay(
                &mut self.blur,
                &mut self.overlay_surface,
                &mut self.state.layer_configured,
            );
            self.mode = mode;
            self.awaiting_gtk_map = true;
            self.reset_buffers();
        }
        let _ = self.conn.flush();
        Ok(())
    }

    pub(crate) fn set_click_through(&mut self, enabled: bool) -> Result<(), SurfaceError> {
        self.click_through = enabled;
        self.apply_input_region();
        self.conn
            .flush()
            .map_err(|e| SurfaceError::Platform(e.to_string()))
    }

    pub(crate) fn set_material(&mut self, material: WindowMaterial) -> Result<(), SurfaceError> {
        self.material = material;
        self.apply_blur();
        self.conn
            .flush()
            .map_err(|e| SurfaceError::Platform(e.to_string()))
    }

    pub(crate) fn set_size(&mut self, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if self.width == w && self.height == h {
            return;
        }
        self.width = w;
        self.height = h;
        if let Some((surf, ls)) = &self.overlay_surface {
            ls.set_size(self.width, self.height);
            surf.commit();
            let _ = self.queue.roundtrip(&mut self.state);
            self.needs_full_damage = true;
            let _ = self.conn.flush();
        } else if self.click_through && self.parent_surface.is_some() {
            self.apply_input_region();
            let _ = self.conn.flush();
        }
    }

    pub(crate) fn set_position(&mut self, x: i32, y: i32) {
        let nx = x.max(0);
        let ny = y.max(0);
        if self.pos_x == nx && self.pos_y == ny {
            return;
        }
        self.pos_x = nx;
        self.pos_y = ny;
        if let Some((surf, ls)) = &self.overlay_surface {
            ls.set_margin(self.pos_y, 0, 0, self.pos_x);
            surf.commit();
            let _ = self.conn.flush();
        }
    }

    pub(crate) fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
        if !visible {
            self.awaiting_gtk_map = true;
            destroy_overlay(
                &mut self.blur,
                &mut self.overlay_surface,
                &mut self.state.layer_configured,
            );
            self.clear_normal_sub();
            self.pacer.set_deadline(None);
            self.state.frame_pending = false;
            let _ = self.conn.flush();
        } else if self.uses_overlay(self.mode) {
            self.clear_normal_sub();
            let _ = self.ensure_overlay();
        } else {
            destroy_overlay(
                &mut self.blur,
                &mut self.overlay_surface,
                &mut self.state.layer_configured,
            );
            self.awaiting_gtk_map = true;
            self.needs_full_damage = true;
        }
    }

    pub(crate) fn capabilities(&self) -> SurfaceCapabilities {
        wayland_capabilities(
            self.state.layer_shell.is_some(),
            self.state.kde_blur_mgr.is_some(),
            self.material,
        )
    }
}

impl Drop for WaylandSurface {
    fn drop(&mut self) {
        self.pacer.set_deadline(None);
        destroy_overlay(
            &mut self.blur,
            &mut self.overlay_surface,
            &mut self.state.layer_configured,
        );
        self.clear_normal_sub();
        for slot in &mut self.slots {
            if let Some(old) = slot.take() {
                old.destroy();
            }
        }
        let _ = self.conn.flush();
    }
}
