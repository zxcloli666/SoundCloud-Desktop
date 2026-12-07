use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;

use scd_paint::Rect;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Dwm::{DWM_BB_ENABLE, DWM_BLURBEHIND, DwmEnableBlurBehindWindow};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, HBITMAP,
    HDC, HGDIOBJ, ReleaseDC, SelectObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, SetWindowLongPtrW, ULW_ALPHA, UPDATELAYEREDWINDOWINFO,
    UpdateLayeredWindowIndirect, WS_EX_LAYERED,
};

use crate::dirty::{PixelRect, copy_rgba_to_bgra_rect, logical_damage_to_pixels};
use crate::types::SurfaceError;

struct DibBacking {
    mem_dc: HDC,
    dib: HBITMAP,
    old_obj: HGDIOBJ,
    bits: *mut u8,
    width: u32,
    height: u32,
}

impl Drop for DibBacking {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.mem_dc, self.old_obj);
            let _ = DeleteObject(self.dib.into());
            let _ = DeleteDC(self.mem_dc);
        }
    }
}

pub(crate) struct LayeredPresenter {
    hwnd: HWND,
    backing: Option<DibBacking>,
    full_needed: bool,
}

impl LayeredPresenter {
    pub(crate) fn new(hwnd: HWND) -> Self {
        let bb = DWM_BLURBEHIND {
            dwFlags: DWM_BB_ENABLE,
            fEnable: false.into(),
            hRgnBlur: windows::Win32::Graphics::Gdi::HRGN::default(),
            fTransitionOnMaximized: false.into(),
        };
        unsafe {
            let _ = DwmEnableBlurBehindWindow(hwnd, &bb);
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | WS_EX_LAYERED.0 as isize);
        }
        Self {
            hwnd,
            backing: None,
            full_needed: true,
        }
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
        let needs_alloc = self
            .backing
            .as_ref()
            .is_none_or(|b| b.width != width || b.height != height);
        if needs_alloc {
            self.backing = Some(allocate_dib(width, height)?);
            self.full_needed = true;
        }

        let rect = if self.full_needed {
            PixelRect::full(width, height)
        } else {
            logical_damage_to_pixels(damage, width, height, scale)
        };
        let backing = self.backing.as_ref().unwrap();
        let stride = (width as usize) * 4;
        let dst = unsafe { std::slice::from_raw_parts_mut(backing.bits, expected) };
        let copied = copy_rgba_to_bgra_rect(rgba_premul, width, dst, stride, rect);

        let size = SIZE {
            cx: width as i32,
            cy: height as i32,
        };
        let src_pt = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let dirty_rc = RECT {
            left: rect.x as i32,
            top: rect.y as i32,
            right: rect.right() as i32,
            bottom: rect.bottom() as i32,
        };
        let screen_dc = unsafe { GetDC(None) };
        let info = UPDATELAYEREDWINDOWINFO {
            cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
            hdcDst: screen_dc,
            pptDst: ptr::null(),
            psize: if self.full_needed { &size } else { ptr::null() },
            hdcSrc: backing.mem_dc,
            pptSrc: &src_pt,
            crKey: COLORREF(0),
            pblend: &blend,
            dwFlags: ULW_ALPHA,
            prcDirty: if self.full_needed {
                ptr::null()
            } else {
                &dirty_rc
            },
        };
        let ok = unsafe { UpdateLayeredWindowIndirect(self.hwnd, &info) };
        unsafe {
            ReleaseDC(None, screen_dc);
        }
        if !ok.as_bool() {
            return Err(SurfaceError::Present(
                "UpdateLayeredWindowIndirect failed".into(),
            ));
        }
        self.full_needed = false;
        Ok(copied)
    }
}

fn allocate_dib(width: u32, height: u32) -> Result<DibBacking, SurfaceError> {
    unsafe {
        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                biHeight: -(height as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = ptr::null_mut();
        let dib = CreateDIBSection(Some(mem_dc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
            .map_err(|e| {
                let _ = DeleteDC(mem_dc);
                ReleaseDC(None, screen_dc);
                SurfaceError::Present(e.to_string())
            })?;
        ReleaseDC(None, screen_dc);
        if bits.is_null() {
            let _ = DeleteObject(dib.into());
            let _ = DeleteDC(mem_dc);
            return Err(SurfaceError::Present("DIBSection null bits".into()));
        }
        let old_obj = SelectObject(mem_dc, dib.into());
        Ok(DibBacking {
            mem_dc,
            dib,
            old_obj,
            bits: bits.cast::<u8>(),
            width,
            height,
        })
    }
}
