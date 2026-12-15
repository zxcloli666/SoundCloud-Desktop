use gdk::{WindowState, WindowTypeHint};
use gtk::prelude::*;
use tao::platform::unix::WindowExtUnix;
use tao::window::Window;

use crate::snapshot::occlusion::{ScreenRect, is_rect_covered};

pub(super) struct LinuxOcclusionWatcher {
    is_x11: bool,
}

impl LinuxOcclusionWatcher {
    pub(super) fn attach(window: &Window) -> Self {
        let is_x11 = window.gtk_window().display().type_().name().contains("X11");
        Self { is_x11 }
    }

    pub(super) fn needs_unfocused_poll(&self) -> bool {
        self.is_x11
    }

    pub(super) fn is_occluded(&self, window: &Window) -> bool {
        if !self.is_x11 {
            return false;
        }
        let gtk_win = window.gtk_window();
        let Some(our_gdk) = gtk_win.window() else {
            return false;
        };
        if !our_gdk.is_viewable() {
            return true;
        }
        let Some(screen) = GtkWindowExt::screen(gtk_win) else {
            return false;
        };
        let our_rect = rect_from_gdk(our_gdk.frame_extents());
        if our_rect.is_empty() {
            return false;
        }
        let stack = screen.window_stack();
        let Some(pos) = stack.iter().position(|w| w == &our_gdk) else {
            return false;
        };

        let mut occluders = Vec::new();
        for w in &stack[pos + 1..] {
            if !w.is_visible() || !w.is_viewable() {
                continue;
            }
            if w.state()
                .intersects(WindowState::ICONIFIED | WindowState::WITHDRAWN)
            {
                continue;
            }
            if matches!(
                w.type_hint(),
                WindowTypeHint::Desktop
                    | WindowTypeHint::Dock
                    | WindowTypeHint::Splashscreen
                    | WindowTypeHint::Notification
                    | WindowTypeHint::Tooltip
                    | WindowTypeHint::Utility
                    | WindowTypeHint::PopupMenu
                    | WindowTypeHint::DropdownMenu
            ) {
                continue;
            }
            let r = rect_from_gdk(w.frame_extents());
            if !r.is_empty() && r.intersect(our_rect).is_some() {
                occluders.push(r);
            }
        }
        is_rect_covered(our_rect, &occluders)
    }
}

fn rect_from_gdk(r: gdk::Rectangle) -> ScreenRect {
    ScreenRect::new(
        r.x(),
        r.y(),
        r.x().saturating_add(r.width()),
        r.y().saturating_add(r.height()),
    )
}
