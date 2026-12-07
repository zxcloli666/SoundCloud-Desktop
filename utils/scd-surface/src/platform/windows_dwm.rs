use std::ffi::c_void;
use std::mem::size_of_val;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DWMSBT_MAINWINDOW, DWMSBT_NONE, DWMSBT_TRANSIENTWINDOW, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
    DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_DONOTROUND, DWMWCP_ROUND, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows::Win32::UI::Controls::MARGINS;

use crate::types::WindowMaterial;

pub(crate) const WIN11_21H2_BUILD: u32 = 22000;
pub(crate) const WIN11_22H2_BUILD: u32 = 22621;

pub(crate) fn windows_build_number() -> u32 {
    windows_registry::LOCAL_MACHINE
        .open(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|k| k.get_string("CurrentBuildNumber"))
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0)
}

pub(crate) fn apply_dwm_material(
    hwnd: HWND,
    build: u32,
    dark: bool,
    material: WindowMaterial,
    allow_backdrop: bool,
) {
    if build < WIN11_21H2_BUILD {
        return;
    }
    let wants_backdrop = allow_backdrop
        && build >= WIN11_22H2_BUILD
        && matches!(
            material,
            WindowMaterial::Acrylic | WindowMaterial::Mica | WindowMaterial::Auto
        );
    let dark_val = i32::from(dark);
    let corner = if wants_backdrop {
        DWMWCP_ROUND
    } else {
        DWMWCP_DONOTROUND
    };
    let no_border = DWMWA_COLOR_NONE;
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark_val).cast::<c_void>(),
            size_of_val(&dark_val) as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const corner).cast::<c_void>(),
            size_of_val(&corner) as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&raw const no_border).cast::<c_void>(),
            size_of_val(&no_border) as u32,
        );
    }
    if build < WIN11_22H2_BUILD || !allow_backdrop {
        return;
    }
    let backdrop = if wants_backdrop {
        match material {
            WindowMaterial::Mica => DWMSBT_MAINWINDOW,
            _ => DWMSBT_TRANSIENTWINDOW,
        }
    } else {
        DWMSBT_NONE
    };
    let margins = if wants_backdrop {
        MARGINS {
            cxLeftWidth: -1,
            cxRightWidth: -1,
            cyTopHeight: -1,
            cyBottomHeight: -1,
        }
    } else {
        MARGINS {
            cxLeftWidth: 0,
            cxRightWidth: 0,
            cyTopHeight: 0,
            cyBottomHeight: 0,
        }
    };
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
