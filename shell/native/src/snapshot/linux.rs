use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use cairo::{Filter, ImageSurface, Surface};
use gdk::{EventMask, WindowState};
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
use crate::snapshot::store_pending_snapshot;

pub struct SnapshotImage {
    surface: ImageSurface,
    width: u32,
    height: u32,
}

impl SnapshotImage {
    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }
}

struct DrawState {
    bg: (u8, u8, u8, u8),
    stored: Option<SnapshotImage>,
}

pub struct PlatformSnapshotLayer {
    web_host: gtk::Box,
    snapshot_box: gtk::EventBox,
    snapshot_area: gtk::DrawingArea,
    draw_state: Rc<RefCell<DrawState>>,
}

impl PlatformSnapshotLayer {
    pub fn attach(
        window: &Window,
        proxy: &EventLoopProxy<UserEvent>,
        bg: (u8, u8, u8, u8),
    ) -> Self {
        let overlay = gtk::Overlay::new();
        let web_host = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let snapshot_box = gtk::EventBox::new();
        snapshot_box.set_no_show_all(true);
        snapshot_box.set_visible_window(true);
        snapshot_box.set_above_child(true);
        snapshot_box.set_can_focus(true);
        snapshot_box.add_events(
            EventMask::BUTTON_PRESS_MASK
                | EventMask::BUTTON_RELEASE_MASK
                | EventMask::SCROLL_MASK
                | EventMask::POINTER_MOTION_MASK
                | EventMask::KEY_PRESS_MASK
                | EventMask::KEY_RELEASE_MASK,
        );
        snapshot_box.connect_button_press_event(|_, _| Propagation::Stop);
        snapshot_box.connect_button_release_event(|_, _| Propagation::Stop);
        snapshot_box.connect_scroll_event(|_, _| Propagation::Stop);
        snapshot_box.connect_motion_notify_event(|_, _| Propagation::Stop);
        snapshot_box.connect_key_press_event(|_, _| Propagation::Stop);
        snapshot_box.connect_key_release_event(|_, _| Propagation::Stop);
        snapshot_box.connect_realize(|widget| {
            if let Some(gdk_win) = widget.window() {
                gdk_win.set_cursor(None);
            }
        });

        let snapshot_area = gtk::DrawingArea::new();
        let draw_state = Rc::new(RefCell::new(DrawState { bg, stored: None }));
        let draw_ref = Rc::clone(&draw_state);
        snapshot_area.connect_draw(move |area, cr| {
            let alloc = area.allocation();
            let dst_w = f64::from(alloc.width().max(1));
            let dst_h = f64::from(alloc.height().max(1));
            let st = draw_ref.borrow();
            cr.set_source_rgb(
                f64::from(st.bg.0) / 255.0,
                f64::from(st.bg.1) / 255.0,
                f64::from(st.bg.2) / 255.0,
            );
            let _ = cr.paint();
            if let Some(img) = &st.stored
                && img.width > 0
                && img.height > 0
            {
                let (dsx, dsy) = img.surface.device_scale();
                let sx_dev = if dsx > 0.0 { dsx } else { 1.0 };
                let sy_dev = if dsy > 0.0 { dsy } else { 1.0 };
                let src_w = f64::from(img.width) / sx_dev;
                let src_h = f64::from(img.height) / sy_dev;
                let scale = (dst_w / src_w).min(dst_h / src_h);
                let fw = src_w * scale;
                let fh = src_h * scale;
                let ox = (dst_w - fw) / 2.0;
                let oy = (dst_h - fh) / 2.0;
                let _ = cr.save();
                cr.translate(ox, oy);
                cr.scale(scale, scale);
                let _ = cr.set_source_surface(&img.surface, 0.0, 0.0);
                cr.source().set_filter(Filter::Bilinear);
                let _ = cr.paint();
                let _ = cr.restore();
            }
            Propagation::Stop
        });

        snapshot_box.add(&snapshot_area);
        overlay.add(&web_host);
        overlay.add_overlay(&snapshot_box);
        if let Some(vbox) = window.default_vbox() {
            vbox.pack_start(&overlay, true, true, 0);
        }
        web_host.show();
        snapshot_area.show();
        overlay.show();
        snapshot_box.hide();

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

        Self {
            web_host,
            snapshot_box,
            snapshot_area,
            draw_state,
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
                            if width > 0 && height > 0 {
                                store_pending_snapshot(
                                    seq,
                                    SnapshotImage {
                                        surface,
                                        width,
                                        height,
                                    },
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
        self.draw_state.borrow_mut().bg = bg;
        self.snapshot_box.show();
        self.snapshot_box.grab_focus();
        self.snapshot_area.queue_draw();
    }

    pub fn keep_on_top_after_webview_create(&mut self, _window: &Window) {
        self.snapshot_box.show();
        self.snapshot_box.grab_focus();
        self.snapshot_area.queue_draw();
    }

    pub fn swap_to_live(&mut self, window: &Window, webview: &WebView) {
        self.snapshot_box.hide();
        self.draw_state.borrow_mut().stored = None;
        if window.is_focused() {
            let _ = webview.focus();
        }
    }

    pub fn clear_and_hide(&mut self, _window: &Window) {
        self.snapshot_box.hide();
        self.draw_state.borrow_mut().stored = None;
    }

    pub fn set_background(&mut self, _window: &Window, bg: (u8, u8, u8, u8)) {
        self.draw_state.borrow_mut().bg = bg;
        if self.snapshot_box.is_visible() {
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
        if self.snapshot_box.is_visible() {
            self.snapshot_area.queue_draw();
        }
    }

    pub fn set_can_intercept_minimize(&self, _enabled: bool) {}

    pub fn begin_atomic_create(&self) {}

    pub fn commit_atomic_create(&self) {}

    pub fn finish_minimize(&mut self, window: &Window) {
        window.set_minimized(true);
    }
}

fn inspect_surface(surface: Surface) -> Option<(ImageSurface, u32, u32, usize)> {
    let mut img = ImageSurface::try_from(surface).ok()?;
    img.flush();
    let width = img.width().max(0) as u32;
    let height = img.height().max(0) as u32;
    let stride = img.stride().max(0) as usize;
    let mut colors = HashSet::new();
    if width > 0
        && height > 0
        && stride >= (width as usize) * 4
        && let Ok(data) = img.data()
    {
        let step_y = (height / 24).max(1) as usize;
        let step_x = (width / 24).max(1) as usize;
        for y in (0..height as usize).step_by(step_y) {
            let row = y * stride;
            for x in (0..width as usize).step_by(step_x) {
                let off = row + x * 4;
                if off + 4 <= data.len() {
                    let px = u32::from_le_bytes([
                        data[off],
                        data[off + 1],
                        data[off + 2],
                        data[off + 3],
                    ]);
                    colors.insert(px);
                }
            }
        }
    }
    let count = colors.len();
    Some((img, width, height, count))
}
