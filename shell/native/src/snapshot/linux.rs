use std::cell::RefCell;
use std::rc::Rc;

use cairo::ImageSurface;
use gdk::WindowState;
use gtk::glib::Propagation;
use gtk::prelude::*;
use tao::dpi::PhysicalSize;
use tao::event_loop::EventLoopProxy;
use tao::platform::unix::WindowExtUnix;
use tao::window::Window;
use webkit2gtk::{SnapshotOptions, SnapshotRegion, WebViewExt as WebKitWebViewExt};
use wry::{WebView, WebViewExtUnix};

use crate::UserEvent;
use crate::minimize::MinimizeEvent;
use crate::snapshot::linux_draw::{
    DrawState, build_snapshot_area, inspect_surface, raise_overlay_window,
};
use crate::snapshot::linux_occlusion::LinuxOcclusionWatcher;
use crate::snapshot::store_pending_snapshot;

pub struct SnapshotImage {
    pub(super) surface: ImageSurface,
    pub(super) width: u32,
    pub(super) height: u32,
}

impl SnapshotImage {
    pub fn from_premul_rgba(rgba: &[u8], width: u32, height: u32, scale: f64) -> Option<Self> {
        let expected = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        if width == 0 || height == 0 || rgba.len() < expected {
            return None;
        }
        let w = i32::try_from(width).ok()?;
        let h = i32::try_from(height).ok()?;
        let mut surface = ImageSurface::create(cairo::Format::ARgb32, w, h).ok()?;
        let stride = usize::try_from(surface.stride()).ok()?;
        {
            let mut data = surface.data().ok()?;
            let row_bytes = (width as usize) * 4;
            for y in 0..height as usize {
                let src_row = &rgba[y * row_bytes..(y + 1) * row_bytes];
                let dst_row = &mut data[y * stride..y * stride + row_bytes];
                for (src, dst) in src_row
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(dst_row.as_chunks_mut::<4>().0.iter_mut())
                {
                    let px = (u32::from(src[3]) << 24)
                        | (u32::from(src[0]) << 16)
                        | (u32::from(src[1]) << 8)
                        | u32::from(src[2]);
                    *dst = px.to_ne_bytes();
                }
            }
        }
        let dev_scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        surface.set_device_scale(dev_scale, dev_scale);
        Some(Self {
            surface,
            width,
            height,
        })
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }
}

pub struct PlatformSnapshotLayer {
    overlay: gtk::Overlay,
    web_host: gtk::Box,
    snapshot_area: gtk::DrawingArea,
    draw_state: Rc<RefCell<DrawState>>,
    occlusion: LinuxOcclusionWatcher,
}

impl PlatformSnapshotLayer {
    pub fn attach(
        window: &Window,
        proxy: &EventLoopProxy<UserEvent>,
        bg: (u8, u8, u8, u8),
    ) -> Self {
        let overlay = gtk::Overlay::new();
        overlay.set_hexpand(true);
        overlay.set_vexpand(true);
        let web_host = gtk::Box::new(gtk::Orientation::Vertical, 0);
        web_host.set_hexpand(true);
        web_host.set_vexpand(true);
        let draw_state = Rc::new(RefCell::new(DrawState {
            bg,
            stored: None,
            log_next_draw: false,
            interactive: false,
        }));
        let snapshot_area = build_snapshot_area(&draw_state, proxy.clone());

        let area_weak = snapshot_area.downgrade();
        let overlay_weak = overlay.downgrade();
        web_host.connect_add(move |_, child| {
            let area_map = area_weak.clone();
            let overlay_map = overlay_weak.clone();
            child.connect_map(move |_| {
                if let (Some(area), Some(ov)) = (area_map.upgrade(), overlay_map.upgrade())
                    && area.is_visible()
                {
                    ov.reorder_overlay(&area, -1);
                    raise_overlay_window(&area);
                    area.queue_draw();
                }
            });
            let area_realize = area_weak.clone();
            let overlay_realize = overlay_weak.clone();
            child.connect_realize(move |_| {
                if let (Some(area), Some(ov)) = (area_realize.upgrade(), overlay_realize.upgrade())
                    && area.is_visible()
                {
                    ov.reorder_overlay(&area, -1);
                    raise_overlay_window(&area);
                    area.queue_draw();
                }
            });
        });

        overlay.add(&web_host);
        overlay.add_overlay(&snapshot_area);
        overlay.set_overlay_pass_through(&snapshot_area, false);
        if let Some(vbox) = window.default_vbox() {
            vbox.pack_start(&overlay, true, true, 0);
            vbox.show();
        }
        web_host.show();
        overlay.show();
        snapshot_area.hide();

        let state_proxy = proxy.clone();
        window
            .gtk_window()
            .connect_window_state_event(move |_, ev| {
                if ev.changed_mask().contains(WindowState::ICONIFIED) {
                    let iconified = ev.new_window_state().contains(WindowState::ICONIFIED);
                    let msg = if iconified {
                        MinimizeEvent::OsWillMinimize
                    } else {
                        MinimizeEvent::OsRestored
                    };
                    let _ = state_proxy.send_event(UserEvent::Minimize(msg));
                }
                Propagation::Proceed
            });

        let occlusion = LinuxOcclusionWatcher::attach(window);

        Self {
            overlay,
            web_host,
            snapshot_area,
            draw_state,
            occlusion,
        }
    }

    pub fn webview_container(&self) -> &gtk::Box {
        &self.web_host
    }

    pub fn capture_webview(webview: &WebView, seq: u64, proxy: &EventLoopProxy<UserEvent>) {
        let wk = webview.webview();
        let done_proxy = proxy.clone();
        wk.snapshot(
            SnapshotRegion::Visible,
            SnapshotOptions::NONE,
            None::<&webkit2gtk::gio::Cancellable>,
            move |res| {
                match res {
                    Ok(surface) => {
                        if let Some((surface, width, height, distinct_colors)) =
                            inspect_surface(surface)
                        {
                            tracing::info!(
                                seq,
                                width,
                                height,
                                distinct_colors,
                                "[MainWindow] captured linux webview snapshot"
                            );
                            if width > 0 && height > 0 && distinct_colors > 1 {
                                store_pending_snapshot(
                                    seq,
                                    SnapshotImage {
                                        surface,
                                        width,
                                        height,
                                    },
                                );
                            } else {
                                tracing::warn!(
                                    seq,
                                    width,
                                    height,
                                    distinct_colors,
                                    "[MainWindow] ignoring blank linux webview snapshot"
                                );
                            }
                        } else {
                            tracing::warn!(seq, "[MainWindow] linux snapshot was not image");
                        }
                    }
                    Err(error) => {
                        tracing::warn!(seq, %error, "[MainWindow] linux webview snapshot failed");
                    }
                }
                let _ =
                    done_proxy.send_event(UserEvent::Minimize(MinimizeEvent::SnapshotReady(seq)));
            },
        );
    }

    pub fn set_snapshot(&mut self, image: SnapshotImage) {
        self.draw_state.borrow_mut().stored = Some(image);
        self.snapshot_area.queue_draw();
    }

    pub fn snapshot_dimensions(&self) -> Option<(u32, u32)> {
        self.draw_state
            .borrow()
            .stored
            .as_ref()
            .map(SnapshotImage::dimensions)
    }

    pub fn show_snapshot(&mut self, _window: &Window, bg: (u8, u8, u8, u8)) {
        {
            let mut st = self.draw_state.borrow_mut();
            st.bg = bg;
            st.interactive = false;
        }
        self.snapshot_area.show();
        self.overlay.reorder_overlay(&self.snapshot_area, -1);
        raise_overlay_window(&self.snapshot_area);
        self.snapshot_area.grab_focus();
        self.snapshot_area.queue_draw();
    }

    pub fn show_interactive_image(
        &mut self,
        _window: &Window,
        image: SnapshotImage,
        bg: (u8, u8, u8, u8),
    ) {
        {
            let mut st = self.draw_state.borrow_mut();
            st.bg = bg;
            st.stored = Some(image);
            st.interactive = true;
            st.log_next_draw = false;
        }
        if !self.snapshot_area.is_visible() {
            self.snapshot_area.show();
            self.overlay.reorder_overlay(&self.snapshot_area, -1);
            raise_overlay_window(&self.snapshot_area);
            self.snapshot_area.grab_focus();
        }
        self.snapshot_area.queue_draw();
    }

    pub fn keep_on_top_after_webview_create(&mut self, _window: &Window) {
        self.draw_state.borrow_mut().log_next_draw = true;
        self.snapshot_area.show();
        self.overlay.reorder_overlay(&self.snapshot_area, -1);
        raise_overlay_window(&self.snapshot_area);
        self.snapshot_area.grab_focus();
        self.snapshot_area.queue_draw();
    }

    pub fn swap_to_live(&mut self, window: &Window, webview: &WebView) {
        self.snapshot_area.hide();
        let mut st = self.draw_state.borrow_mut();
        st.stored = None;
        st.log_next_draw = false;
        st.interactive = false;
        drop(st);
        if window.is_focused() {
            let _ = webview.focus();
        }
    }

    pub fn clear_and_hide(&mut self, _window: &Window) {
        self.snapshot_area.hide();
        let mut st = self.draw_state.borrow_mut();
        st.stored = None;
        st.log_next_draw = false;
        st.interactive = false;
    }

    pub fn set_background(&mut self, _window: &Window, bg: (u8, u8, u8, u8)) {
        self.draw_state.borrow_mut().bg = bg;
        if self.snapshot_area.is_visible() {
            self.snapshot_area.queue_draw();
        }
    }

    pub fn on_resized(
        &mut self,
        _window: &Window,
        _size: PhysicalSize<u32>,
        _webview: Option<&WebView>,
        _restoring: bool,
    ) {
        if self.snapshot_area.is_visible() {
            raise_overlay_window(&self.snapshot_area);
            self.snapshot_area.queue_draw();
        }
    }

    pub fn set_can_intercept_minimize(&self, _enabled: bool) {}

    pub fn begin_atomic_create(&self) {}

    pub fn commit_atomic_create(&self) {}

    pub fn finish_minimize(&mut self, window: &Window) {
        window.set_minimized(true);
    }

    pub fn is_occluded(&self, window: &Window) -> bool {
        self.occlusion.is_occluded(window)
    }

    pub fn clear_occlusion_recheck(&self) {}

    pub fn needs_unfocused_occlusion_poll(&self) -> bool {
        self.occlusion.needs_unfocused_poll()
    }

    pub fn is_minimize_state_reliable(&self) -> bool {
        self.occlusion.needs_unfocused_poll()
    }
}
