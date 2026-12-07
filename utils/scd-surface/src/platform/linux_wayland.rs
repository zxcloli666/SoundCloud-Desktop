use std::ffi::c_void;
use std::time::{Duration, Instant};

use scd_paint::Rect;
use tao::event_loop::EventLoopProxy;
use wayland_backend::sys::client::{Backend, ObjectId};
use wayland_client::protocol::wl_surface;
use wayland_client::{Connection, EventQueue, Proxy};
use wayland_protocols_plasma::blur::client::org_kde_kwin_blur;
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1;

use crate::dirty::{PixelRect, logical_damage_to_pixels};
use crate::pacer::TimerPacer;
use crate::platform::linux_wayland_helpers::{
    apply_wayland_blur, apply_wayland_input_region, copy_slot_damage, create_overlay_layer_surface,
    wayland_capabilities,
};
use crate::platform::linux_wayland_shm::{
    RegistryState, ShmSlot, drain_wayland_queue, ensure_double_shm,
};
use crate::types::{SurfaceCapabilities, SurfaceError, SurfaceEvent, WindowMaterial, WindowMode};

pub(crate) struct WaylandSurface {
    conn: Connection,
    queue: EventQueue<RegistryState>,
    state: RegistryState,
    base_surface: wl_surface::WlSurface,
    overlay_surface: Option<(
        wl_surface::WlSurface,
        zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
    )>,
    blur: Option<org_kde_kwin_blur::OrgKdeKwinBlur>,
    slots: [Option<ShmSlot>; 2],
    last_slot: usize,
    prev_damage: Option<PixelRect>,
    pacer: TimerPacer,
    pacing_deadline: Option<Instant>,
    frame_sent_at: Instant,
    mode: WindowMode,
    material: WindowMaterial,
    click_through: bool,
    width: u32,
    height: u32,
    pos_x: i32,
    pos_y: i32,
}

impl WaylandSurface {
    pub(crate) fn new(
        display_ptr: *mut c_void,
        surface_ptr: *mut c_void,
        width: u32,
        height: u32,
        proxy: EventLoopProxy<SurfaceEvent>,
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

        let surface_id = unsafe {
            ObjectId::from_ptr(wl_surface::WlSurface::interface(), surface_ptr.cast())
                .map_err(|e| SurfaceError::Platform(e.to_string()))?
        };
        let base_surface = wl_surface::WlSurface::from_id(&conn, surface_id)
            .map_err(|e| SurfaceError::Platform(e.to_string()))?;

        Ok(Self {
            conn,
            queue,
            state,
            base_surface,
            overlay_surface: None,
            blur: None,
            slots: [None, None],
            last_slot: 1,
            prev_damage: None,
            pacer: TimerPacer::new(proxy),
            pacing_deadline: None,
            frame_sent_at: Instant::now(),
            mode: WindowMode::Normal,
            material: WindowMaterial::None,
            click_through: false,
            width: width.max(1),
            height: height.max(1),
            pos_x: 0,
            pos_y: 0,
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
        let expected = (width as usize) * (height as usize) * 4;
        if width == 0 || height == 0 || rgba_premul.len() < expected {
            return Err(SurfaceError::Present("invalid frame buffer".into()));
        }
        drain_wayland_queue(&self.conn, &mut self.queue, &mut self.state);
        self.width = width;
        self.height = height;
        let qh = self.queue.handle();
        if ensure_double_shm(&mut self.slots, &mut self.state, &qh, width, height)? {
            self.prev_damage = None;
        }

        let idx = if !self.state.slot_busy[1 - self.last_slot] {
            1 - self.last_slot
        } else {
            self.last_slot
        };
        let curr = logical_damage_to_pixels(damage, width, height, scale);
        let (buffer, copied) = copy_slot_damage(
            self.slots[idx].as_mut().unwrap(),
            idx == self.last_slot,
            self.prev_damage,
            rgba_premul,
            width,
            height,
            curr,
        );
        self.state.slot_busy[idx] = true;
        self.last_slot = idx;
        self.prev_damage = Some(curr);

        let attach_cb = self.pacing_deadline.is_some() && !self.state.frame_pending;
        let surface = self.active_surface().clone();
        surface.set_buffer_scale(scale.round().max(1.0) as i32);
        surface.attach(Some(&buffer), 0, 0);
        surface.damage_buffer(
            curr.x as i32,
            curr.y as i32,
            curr.width as i32,
            curr.height as i32,
        );
        if attach_cb {
            let _ = surface.frame(&qh, ());
            self.state.frame_pending = true;
            self.frame_sent_at = Instant::now();
        }
        surface.commit();
        self.conn
            .flush()
            .map_err(|e| SurfaceError::Present(e.to_string()))?;
        Ok(copied)
    }

    pub(crate) fn set_frame_pacing(&mut self, next_deadline: Option<Instant>) {
        self.pacing_deadline = next_deadline;
        if let Some(at) = next_deadline {
            if !self.state.frame_pending {
                let qh = self.queue.handle();
                let surface = self.active_surface().clone();
                let _ = surface.frame(&qh, ());
                surface.commit();
                let _ = self.conn.flush();
                self.state.frame_pending = true;
                self.frame_sent_at = Instant::now();
            }
            let wake = at.max(self.frame_sent_at + Duration::from_millis(16));
            self.pacer.set_deadline(Some(wake));
        } else {
            self.pacer.set_deadline(None);
        }
    }

    pub(crate) fn poll_frame_tick(&mut self) -> bool {
        drain_wayland_queue(&self.conn, &mut self.queue, &mut self.state);
        let now = Instant::now();
        if !self.state.frame_pending {
            if let Some(at) = self.pacing_deadline
                && now < at
            {
                self.pacer.set_deadline(Some(at));
                return false;
            }
            return true;
        }
        if now >= self.frame_sent_at + Duration::from_millis(100) {
            self.state.frame_pending = false;
            return true;
        }
        self.pacer
            .set_deadline(Some(now + Duration::from_millis(4)));
        false
    }

    pub(crate) fn frame_callback_count(&self) -> u64 {
        self.state.frame_done_count
    }

    pub(crate) fn set_mode(&mut self, mode: WindowMode) -> Result<(), SurfaceError> {
        if self.mode == mode {
            return Ok(());
        }
        if matches!(mode, WindowMode::OverlayNoFocus) {
            let Some(layer_shell) = self.state.layer_shell.clone() else {
                return Err(SurfaceError::UnsupportedMode {
                    mode,
                    reason: "compositor lacks zwlr_layer_shell_v1 (GNOME Wayland)".into(),
                });
            };
            let Some(comp) = self.state.compositor.clone() else {
                return Err(SurfaceError::Platform("missing wl_compositor".into()));
            };
            let qh = self.queue.handle();
            let pair = create_overlay_layer_surface(
                &layer_shell,
                &comp,
                &qh,
                self.width,
                self.height,
                self.pos_x,
                self.pos_y,
            );
            let _ = self.queue.roundtrip(&mut self.state);
            self.overlay_surface = Some(pair);
        } else if let Some((surf, ls)) = self.overlay_surface.take() {
            ls.destroy();
            surf.destroy();
        }
        self.mode = mode;
        self.state.frame_pending = false;
        self.apply_input_region();
        self.apply_blur();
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

    pub(crate) fn set_position(&mut self, x: i32, y: i32) {
        self.pos_x = x;
        self.pos_y = y;
        if let Some((surf, ls)) = &self.overlay_surface {
            ls.set_margin(y, 0, 0, x);
            surf.commit();
            let _ = self.conn.flush();
        }
    }

    pub(crate) fn capabilities(&self) -> SurfaceCapabilities {
        wayland_capabilities(
            self.state.layer_shell.is_some(),
            self.state.kde_blur_mgr.is_some(),
            self.material,
        )
    }

    fn active_surface(&self) -> &wl_surface::WlSurface {
        self.overlay_surface
            .as_ref()
            .map(|(s, _)| s)
            .unwrap_or(&self.base_surface)
    }

    fn apply_input_region(&self) {
        let qh = self.queue.handle();
        let comp = self.state.compositor.as_ref();
        apply_wayland_input_region(self.active_surface(), comp, &qh, self.click_through);
    }

    fn apply_blur(&mut self) {
        let qh = self.queue.handle();
        let surf = self.active_surface().clone();
        let mgr = self.state.kde_blur_mgr.as_ref();
        apply_wayland_blur(&mut self.blur, &surf, mgr, &qh, self.material);
    }
}
