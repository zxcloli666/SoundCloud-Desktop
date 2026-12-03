use std::ffi::c_void;
use std::mem::{size_of, size_of_val};

use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Dwm::{
    DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmExtendFrameIntoClientArea,
    DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{HWND_TOPMOST, SWP_NOACTIVATE, SetWindowPos};

use crate::action::TrayAnchor;
use crate::menu_placement::{
    MonitorBounds, TRAY_MENU_GAP_WINDOWS, TRAY_MENU_MARGIN, TRAY_MENU_WIDTH_WINDOWS, WorkArea,
    anchor_center, place_flyout,
};

const WIN11_21H2_BUILD: u32 = 22000;
const WIN11_22H2_BUILD: u32 = 22621;

pub(crate) fn position_flyout(hwnd: HWND, anchor: &TrayAnchor, height: f64) {
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let scale = if dpi > 0 { f64::from(dpi) / 96.0 } else { 1.0 };
    let bounds = monitor_bounds(anchor, scale);
    let point = place_flyout(
        anchor,
        (TRAY_MENU_WIDTH_WINDOWS, height),
        bounds,
        TRAY_MENU_GAP_WINDOWS,
        TRAY_MENU_MARGIN,
    );
    let width_px = (TRAY_MENU_WIDTH_WINDOWS * scale).round() as i32;
    let height_px = (height * scale).round() as i32;
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            point.x,
            point.y,
            width_px,
            height_px,
            SWP_NOACTIVATE,
        );
    }
}

pub(crate) fn apply_surface(hwnd: HWND, build: u32, dark: bool) {
    apply_dark_mode(hwnd, build, dark);
    if build >= WIN11_21H2_BUILD {
        let corner = DWMWCP_ROUND;
        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&raw const corner).cast::<c_void>(),
                size_of_val(&corner) as u32,
            );
        }
    }
    if build >= WIN11_22H2_BUILD {
        let margins = MARGINS {
            cxLeftWidth: -1,
            cxRightWidth: -1,
            cyTopHeight: -1,
            cyBottomHeight: -1,
        };
        let backdrop = DWMSBT_TRANSIENTWINDOW;
        unsafe {
            let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                (&raw const backdrop).cast::<c_void>(),
                size_of_val(&backdrop) as u32,
            );
        }
    }
}

pub(crate) fn apply_dark_mode(hwnd: HWND, build: u32, dark: bool) {
    if build < WIN11_21H2_BUILD {
        return;
    }
    let value: i32 = i32::from(dark);
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const value).cast::<c_void>(),
            size_of_val(&value) as u32,
        );
    }
}

pub(crate) fn windows_build_number() -> u32 {
    windows_registry::LOCAL_MACHINE
        .open(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|key| key.get_string("CurrentBuildNumber"))
        .ok()
        .and_then(|raw| raw.trim().parse::<u32>().ok())
        .unwrap_or(0)
}

fn monitor_bounds(anchor: &TrayAnchor, scale: f64) -> MonitorBounds {
    let (ax, ay) = anchor_center(anchor).unwrap_or((0.0, 0.0));
    let pt = POINT {
        x: ax.round() as i32,
        y: ay.round() as i32,
    };
    let hmon = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if unsafe { GetMonitorInfoW(hmon, &mut info) }.as_bool() {
        let m = info.rcMonitor;
        let w = info.rcWork;
        MonitorBounds {
            monitor: WorkArea {
                x: f64::from(m.left),
                y: f64::from(m.top),
                width: f64::from(m.right - m.left),
                height: f64::from(m.bottom - m.top),
            },
            work: WorkArea {
                x: f64::from(w.left),
                y: f64::from(w.top),
                width: f64::from(w.right - w.left),
                height: f64::from(w.bottom - w.top),
            },
            scale,
        }
    } else {
        let area = WorkArea {
            x: 0.0,
            y: 0.0,
            width: 1920.0,
            height: 1080.0,
        };
        MonitorBounds {
            monitor: area,
            work: area,
            scale,
        }
    }
}
