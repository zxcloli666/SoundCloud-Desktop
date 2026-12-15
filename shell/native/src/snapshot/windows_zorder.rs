use std::ffi::c_void;
use std::mem::size_of;

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GW_HWNDPREV, GWL_EXSTYLE, GetLayeredWindowAttributes, GetWindow, GetWindowLongPtrW,
    GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed,
    LAYERED_WINDOW_ATTRIBUTES_FLAGS, LWA_ALPHA, LWA_COLORKEY, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
    WS_EX_TRANSPARENT,
};

use crate::snapshot::occlusion::{ScreenRect, is_rect_covered};

const MAX_ZORDER_WALK: usize = 256;
const ROUNDED_CORNER_INSET_PX: i32 = 8;

pub(super) fn is_window_occluded(hwnd: HWND) -> bool {
    if !unsafe { IsWindowVisible(hwnd) }.as_bool() || unsafe { IsIconic(hwnd) }.as_bool() {
        return false;
    }
    if is_cloaked(hwnd) {
        return true;
    }
    let Some((our_rect, monitor_rect)) = target_and_monitor_rect(hwnd) else {
        return false;
    };

    let mut own_pid = 0u32;
    unsafe {
        let _ = GetWindowThreadProcessId(hwnd, Some(&mut own_pid));
    }

    let mut occluders = Vec::with_capacity(16);
    let mut cur = hwnd;
    for _ in 0..MAX_ZORDER_WALK {
        let Ok(prev) = (unsafe { GetWindow(cur, GW_HWNDPREV) }) else {
            break;
        };
        if prev.is_invalid() || prev == cur {
            break;
        }
        cur = prev;

        if !unsafe { IsWindowVisible(cur) }.as_bool() || unsafe { IsIconic(cur) }.as_bool() {
            continue;
        }
        let mut pid = 0u32;
        unsafe {
            let _ = GetWindowThreadProcessId(cur, Some(&mut pid));
        }
        if pid != 0 && pid == own_pid {
            continue;
        }
        if is_cloaked(cur) || !is_opaque_occluder_style(cur) {
            continue;
        }
        let Some(mut rect) = window_frame_rect(cur) else {
            continue;
        };
        if !unsafe { IsZoomed(cur) }.as_bool() && !rect.contains(monitor_rect) {
            rect = rect.inset(ROUNDED_CORNER_INSET_PX);
        }
        if !rect.is_empty() && rect.intersect(our_rect).is_some() {
            occluders.push(rect);
        }
    }

    is_rect_covered(our_rect, &occluders)
}

fn is_cloaked(hwnd: HWND) -> bool {
    let mut cloaked = 0u32;
    let res = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&mut cloaked as *mut u32).cast::<c_void>(),
            size_of::<u32>() as u32,
        )
    };
    res.is_ok() && cloaked != 0
}

fn is_opaque_occluder_style(hwnd: HWND) -> bool {
    let ex = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
    if (ex & WS_EX_TRANSPARENT.0) != 0 || (ex & WS_EX_TOOLWINDOW.0) != 0 {
        return false;
    }
    if (ex & WS_EX_LAYERED.0) != 0 {
        let mut alpha = 0u8;
        let mut flags = LAYERED_WINDOW_ATTRIBUTES_FLAGS(0);
        let ok =
            unsafe { GetLayeredWindowAttributes(hwnd, None, Some(&mut alpha), Some(&mut flags)) };
        if ok.is_err()
            || (flags.0 & LWA_COLORKEY.0) != 0
            || (flags.0 & LWA_ALPHA.0) == 0
            || alpha < 255
        {
            return false;
        }
    }
    true
}

fn window_frame_rect(hwnd: HWND) -> Option<ScreenRect> {
    let mut rect = RECT::default();
    let dwm_ok = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut rect as *mut RECT).cast::<c_void>(),
            size_of::<RECT>() as u32,
        )
    }
    .is_ok();
    if !dwm_ok && unsafe { GetWindowRect(hwnd, &mut rect) }.is_err() {
        return None;
    }
    let out = ScreenRect::new(rect.left, rect.top, rect.right, rect.bottom);
    (!out.is_empty()).then_some(out)
}

fn target_and_monitor_rect(hwnd: HWND) -> Option<(ScreenRect, ScreenRect)> {
    let raw = window_frame_rect(hwnd)?;
    let hmon = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if unsafe { GetMonitorInfoW(hmon, &mut info) }.as_bool() {
        let mon = ScreenRect::new(
            info.rcMonitor.left,
            info.rcMonitor.top,
            info.rcMonitor.right,
            info.rcMonitor.bottom,
        );
        let clipped = raw.intersect(mon)?;
        Some((clipped, mon))
    } else {
        Some((raw, raw))
    }
}
