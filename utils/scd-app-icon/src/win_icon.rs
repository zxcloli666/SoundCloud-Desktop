use std::ffi::c_void;

use image::RgbaImage;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, DestroyIcon, GetSystemMetrics, GetWindowThreadProcessId, HICON,
    ICON_BIG, ICON_SMALL, LR_DEFAULTCOLOR, SM_CXICON, SM_CXSMICON, SendMessageW, WM_SETICON,
};

const ICON_RESOURCE_VER: u32 = 0x0003_0000;

#[derive(Default)]
pub(crate) struct OwnedIcons {
    pub big: Option<isize>,
    pub small: Option<isize>,
}

impl OwnedIcons {
    pub(crate) fn replace_created(&mut self, next: Self) -> Self {
        Self {
            big: next.big.and_then(|icon| self.big.replace(icon)),
            small: next.small.and_then(|icon| self.small.replace(icon)),
        }
    }

    pub(crate) fn destroy_all(self) {
        destroy(self.big);
        destroy(self.small);
    }
}

pub(crate) fn is_window_thread(hwnd: isize) -> bool {
    unsafe { GetWindowThreadProcessId(HWND(hwnd as *mut c_void), None) == GetCurrentThreadId() }
}

pub(crate) fn build_for_window(hwnd: isize, image: &RgbaImage) -> OwnedIcons {
    let dpi = window_dpi(hwnd);
    let big_px = metric_px(SM_CXICON, dpi).saturating_mul(2).clamp(64, 256);
    let small_px = metric_px(SM_CXSMICON, dpi).clamp(16, 64);
    OwnedIcons {
        big: create_hicon(image, big_px),
        small: create_hicon(image, small_px),
    }
}

pub(crate) fn send_to_window(hwnd: isize, icons: &OwnedIcons) {
    if let Some(big) = icons.big {
        send_icon(hwnd, ICON_BIG, big);
    }
    if let Some(small) = icons.small {
        send_icon(hwnd, ICON_SMALL, small);
    }
}

fn window_dpi(hwnd: isize) -> u32 {
    let dpi = unsafe { GetDpiForWindow(HWND(hwnd as *mut c_void)) };
    if dpi == 0 { 96 } else { dpi }
}

fn metric_px(
    metric: windows::Win32::UI::WindowsAndMessaging::SYSTEM_METRICS_INDEX,
    dpi: u32,
) -> u32 {
    let scaled = unsafe { GetSystemMetricsForDpi(metric, dpi) };
    if scaled > 0 {
        return scaled as u32;
    }
    let fallback = unsafe { GetSystemMetrics(metric) };
    fallback.max(16) as u32
}

fn create_hicon(image: &RgbaImage, size: u32) -> Option<isize> {
    let fitted = sc_app_icon::fit(image, size);
    let png = sc_app_icon::encode(&fitted).ok()?;
    let handle = unsafe {
        CreateIconFromResourceEx(
            &png,
            true,
            ICON_RESOURCE_VER,
            size as i32,
            size as i32,
            LR_DEFAULTCOLOR,
        )
    }
    .ok()?;
    let raw = handle.0 as isize;
    (raw != 0).then_some(raw)
}

fn send_icon(hwnd: isize, kind: u32, hicon: isize) {
    unsafe {
        let _ = SendMessageW(
            HWND(hwnd as *mut c_void),
            WM_SETICON,
            Some(WPARAM(kind as usize)),
            Some(LPARAM(hicon)),
        );
    }
}

fn destroy(hicon: Option<isize>) {
    if let Some(raw) = hicon
        && raw != 0
    {
        unsafe {
            let _ = DestroyIcon(HICON(raw as *mut c_void));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_accepts_every_catalog_preset_at_both_window_icon_sizes() {
        for id in sc_app_icon::preset_ids() {
            let image = sc_app_icon::decode(sc_app_icon::preset_art(id).unwrap()).unwrap();
            let icons = build_for_window(0, &image);
            let valid = icons.big.is_some() && icons.small.is_some();
            icons.destroy_all();
            assert!(valid, "{id}");
        }
    }

    #[test]
    fn keeps_the_handle_the_window_still_uses_after_partial_creation() {
        let mut current = OwnedIcons {
            big: Some(1),
            small: Some(2),
        };
        let replaced = current.replace_created(OwnedIcons {
            big: None,
            small: Some(3),
        });
        assert_eq!((current.big, current.small), (Some(1), Some(3)));
        assert_eq!((replaced.big, replaced.small), (None, Some(2)));
    }
}
