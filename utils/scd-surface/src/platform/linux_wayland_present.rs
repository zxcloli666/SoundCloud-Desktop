use std::ffi::c_void;
use std::ptr;
use std::time::{Duration, Instant};

use scd_paint::Rect;
use wayland_client::protocol::wl_surface;

use crate::dirty::{PixelRect, logical_damage_to_pixels};
use crate::platform::linux_wayland::WaylandSurface;
use crate::platform::linux_wayland_helpers::{
    apply_wayland_blur, apply_wayland_input_region, attach_parent_subsurface, copy_slot_damage,
    create_overlay_layer_surface, destroy_subsurface,
};
use crate::platform::linux_wayland_shm::{drain_wayland_queue, ensure_double_shm};
use crate::types::{SurfaceError, WindowMode};

impl WaylandSurface {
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
        if !self.visible || (!self.uses_overlay(self.mode) && self.awaiting_gtk_map) {
            return Ok(0);
        }
        let Some(surface) = self.active_surface().cloned() else {
            return Ok(0);
        };
        drain_wayland_queue(&self.conn, &mut self.queue, &mut self.state);
        if self.overlay_surface.is_some() && !self.state.layer_configured {
            return Ok(0);
        }
        let s = scale.max(1.0);
        self.width = (f64::from(width) / s).round().max(1.0) as u32;
        self.height = (f64::from(height) / s).round().max(1.0) as u32;
        let qh = self.queue.handle();
        let mut curr = if self.needs_full_damage {
            PixelRect::full(width, height)
        } else {
            logical_damage_to_pixels(damage, width, height, scale)
        };
        if ensure_double_shm(&mut self.slots, &mut self.state, &qh, width, height)? {
            self.prev_damage = None;
            curr = PixelRect::full(width, height);
        }
        let idx = if !self.state.slot_busy[1 - self.last_slot] {
            1 - self.last_slot
        } else {
            self.last_slot
        };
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
        self.needs_full_damage = false;

        let attach_cb = self.pacing_deadline.is_some() && !self.state.frame_pending;
        surface.set_buffer_scale(s.round() as i32);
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
            if !self.state.frame_pending
                && self.visible
                && let Some(surface) = self.active_surface().cloned()
            {
                let qh = self.queue.handle();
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
        let Some(at) = self.pacing_deadline else {
            return false;
        };
        let now = Instant::now();
        if !self.state.frame_pending {
            if now < at {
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

    pub(super) fn active_surface(&self) -> Option<&wl_surface::WlSurface> {
        self.overlay_surface
            .as_ref()
            .map(|(s, _)| s)
            .or_else(|| self.normal_sub.as_ref().map(|(s, _)| s))
            .or(self.parent_surface.as_ref())
    }

    pub(super) fn reset_buffers(&mut self) {
        self.state.slot_busy = [false, false];
        self.state.frame_pending = false;
        self.prev_damage = None;
        self.needs_full_damage = true;
    }

    pub(super) fn clear_normal_sub(&mut self) {
        destroy_subsurface(&mut self.blur, &mut self.normal_sub);
        self.parent_surface = None;
        self.parent_ptr = ptr::null_mut();
    }

    pub(super) fn attach_parent_ptr(&mut self, ptr: *mut c_void) {
        self.clear_normal_sub();
        let qh = self.queue.handle();
        let Some((parent, sub)) = attach_parent_subsurface(
            &self.conn,
            ptr,
            self.state.compositor.as_ref(),
            self.state.subcompositor.as_ref(),
            &qh,
        ) else {
            return;
        };
        self.parent_ptr = ptr;
        self.parent_surface = Some(parent);
        self.normal_sub = sub;
        self.reset_buffers();
        if self.click_through {
            self.apply_input_region();
        }
        self.apply_blur();
        let _ = self.conn.flush();
    }

    pub(super) fn ensure_overlay(&mut self) -> Result<(), SurfaceError> {
        if self.overlay_surface.is_some() {
            return Ok(());
        }
        let Some(ls) = self.state.layer_shell.clone() else {
            return Err(SurfaceError::UnsupportedMode {
                mode: WindowMode::OverlayNoFocus,
                reason: "compositor lacks zwlr_layer_shell_v1 (GNOME Wayland)".into(),
            });
        };
        let Some(comp) = self.state.compositor.clone() else {
            return Err(SurfaceError::Platform("missing wl_compositor".into()));
        };
        let qh = self.queue.handle();
        self.state.layer_configured = false;
        let pair = create_overlay_layer_surface(
            &ls,
            &comp,
            &qh,
            self.width,
            self.height,
            self.pos_x,
            self.pos_y,
        );
        let _ = self.queue.roundtrip(&mut self.state);
        if !self.state.layer_configured {
            let _ = self.queue.roundtrip(&mut self.state);
        }
        self.overlay_surface = Some(pair);
        self.reset_buffers();
        if self.click_through {
            self.apply_input_region();
        }
        self.apply_blur();
        let _ = self.conn.flush();
        Ok(())
    }

    pub(super) fn apply_input_region(&self) {
        let Some(target) = self
            .overlay_surface
            .as_ref()
            .map(|(s, _)| s)
            .or(self.parent_surface.as_ref())
        else {
            return;
        };
        apply_wayland_input_region(
            target,
            self.state.compositor.as_ref(),
            &self.queue.handle(),
            self.click_through,
        );
    }

    pub(super) fn apply_blur(&mut self) {
        let Some(surf) = self.active_surface().cloned() else {
            return;
        };
        apply_wayland_blur(
            &mut self.blur,
            &surf,
            self.state.kde_blur_mgr.as_ref(),
            &self.queue.handle(),
            self.material,
        );
    }
}
