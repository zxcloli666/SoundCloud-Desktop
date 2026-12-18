use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use cairo::{Filter, ImageSurface, Surface};
use gdk::EventMask;
use gtk::glib::Propagation;
use gtk::prelude::*;
use tao::event_loop::EventLoopProxy;

use crate::UserEvent;
use crate::snapshot::OverlayInput;
use crate::snapshot::linux::SnapshotImage;

pub(super) struct DrawState {
    pub(super) bg: (u8, u8, u8, u8),
    pub(super) stored: Option<SnapshotImage>,
    pub(super) log_next_draw: bool,
    pub(super) interactive: bool,
}

pub(super) fn build_snapshot_area(
    draw_state: &Rc<RefCell<DrawState>>,
    proxy: EventLoopProxy<UserEvent>,
) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::new();
    area.set_no_show_all(true);
    area.set_app_paintable(true);
    area.set_can_focus(true);
    area.set_hexpand(true);
    area.set_vexpand(true);
    area.set_halign(gtk::Align::Fill);
    area.set_valign(gtk::Align::Fill);
    area.add_events(
        EventMask::BUTTON_PRESS_MASK
            | EventMask::BUTTON_RELEASE_MASK
            | EventMask::SCROLL_MASK
            | EventMask::POINTER_MOTION_MASK
            | EventMask::LEAVE_NOTIFY_MASK
            | EventMask::KEY_PRESS_MASK
            | EventMask::KEY_RELEASE_MASK,
    );
    let press_state = Rc::clone(draw_state);
    let press_proxy = proxy.clone();
    area.connect_button_press_event(move |_, ev| {
        if press_state.borrow().interactive && ev.button() == 1 {
            let (x, y) = ev.position();
            let _ = press_proxy.send_event(UserEvent::LoadErrorInput(OverlayInput::Down(
                x as f32, y as f32,
            )));
        }
        Propagation::Stop
    });
    let release_state = Rc::clone(draw_state);
    let release_proxy = proxy.clone();
    area.connect_button_release_event(move |_, ev| {
        if release_state.borrow().interactive && ev.button() == 1 {
            let (x, y) = ev.position();
            let _ = release_proxy.send_event(UserEvent::LoadErrorInput(OverlayInput::Up(
                x as f32, y as f32,
            )));
        }
        Propagation::Stop
    });
    area.connect_scroll_event(|_, _| Propagation::Stop);
    let move_state = Rc::clone(draw_state);
    let move_proxy = proxy.clone();
    area.connect_motion_notify_event(move |_, ev| {
        if move_state.borrow().interactive {
            let (x, y) = ev.position();
            let _ = move_proxy.send_event(UserEvent::LoadErrorInput(OverlayInput::Move(
                x as f32, y as f32,
            )));
        }
        Propagation::Stop
    });
    let leave_state = Rc::clone(draw_state);
    let leave_proxy = proxy.clone();
    area.connect_leave_notify_event(move |_, _| {
        if leave_state.borrow().interactive {
            let _ = leave_proxy.send_event(UserEvent::LoadErrorInput(OverlayInput::Leave));
        }
        Propagation::Stop
    });
    let key_state = Rc::clone(draw_state);
    let key_proxy = proxy;
    area.connect_key_press_event(move |_, ev| {
        if key_state.borrow().interactive {
            let key = ev.keyval();
            if key == gdk::keys::constants::Return
                || key == gdk::keys::constants::KP_Enter
                || key == gdk::keys::constants::space
            {
                let _ = key_proxy.send_event(UserEvent::LoadErrorInput(OverlayInput::RetryKey));
            } else if key == gdk::keys::constants::Escape {
                let _ = key_proxy.send_event(UserEvent::LoadErrorInput(OverlayInput::CloseKey));
            }
        }
        Propagation::Stop
    });
    area.connect_key_release_event(|_, _| Propagation::Stop);
    area.connect_realize(|widget| {
        if let Some(gdk_win) = widget.window() {
            gdk_win.set_cursor(None);
        }
        raise_overlay_window(widget);
    });
    area.connect_map(raise_overlay_window);

    let draw_ref = Rc::clone(draw_state);
    area.connect_draw(move |widget, cr| {
        draw_snapshot(widget, cr, &draw_ref);
        Propagation::Stop
    });
    area
}

fn draw_snapshot(
    area: &gtk::DrawingArea,
    cr: &cairo::Context,
    draw_state: &Rc<RefCell<DrawState>>,
) {
    let alloc = area.allocation();
    let dst_w = f64::from(alloc.width().max(1));
    let dst_h = f64::from(alloc.height().max(1));
    let mut st = draw_state.borrow_mut();
    cr.set_source_rgb(
        f64::from(st.bg.0) / 255.0,
        f64::from(st.bg.1) / 255.0,
        f64::from(st.bg.2) / 255.0,
    );
    let _ = cr.paint();
    let mut drew_dims = None;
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
        drew_dims = Some((img.width, img.height));
    }
    if st.log_next_draw && area.is_mapped() && alloc.width() > 1 && alloc.height() > 1 {
        st.log_next_draw = false;
        let (img_w, img_h) = drew_dims.unwrap_or((0, 0));
        tracing::info!(
            width = alloc.width(),
            height = alloc.height(),
            img_w,
            img_h,
            has_image = drew_dims.is_some(),
            "[MainWindow] drew restored linux snapshot"
        );
    }
}

pub(super) fn raise_overlay_window(area: &gtk::DrawingArea) {
    let Some(toplevel_win) = area.toplevel().and_then(|w| w.window()) else {
        return;
    };
    let mut cur = area.window();
    for _ in 0..8 {
        let Some(win) = cur else {
            break;
        };
        if win == toplevel_win {
            break;
        }
        win.raise();
        cur = win.parent();
    }
}

pub(super) fn inspect_surface(surface: Surface) -> Option<(ImageSurface, u32, u32, usize)> {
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
