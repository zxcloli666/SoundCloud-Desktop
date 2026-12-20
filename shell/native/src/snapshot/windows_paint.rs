use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{copy_nonoverlapping, null_mut};

use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_FORCE_ICONIC_REPRESENTATION, DWMWA_HAS_ICONIC_BITMAP, DwmInvalidateIconicBitmaps,
    DwmSetIconicLivePreviewBitmap, DwmSetIconicThumbnail, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleDC, CreateDIBSection,
    CreateSolidBrush, DIB_RGB_COLORS, DeleteDC, DeleteObject, FillRect, HALFTONE, HBITMAP, HDC,
    HGDIOBJ, SRCCOPY, SelectObject, SetBrushOrgEx, SetStretchBltMode, StretchBlt,
};
use windows::Win32::System::Com::{IStream, STATFLAG_NONAME, STATSTG, STREAM_SEEK_SET};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

use crate::snapshot::{fit_rect, scale_bgra_aspect_fit};

const MAX_SNAPSHOT_BYTES: usize = 64 * 1024 * 1024;

pub struct SnapshotImage {
    bitmap: HBITMAP,
    bits: *const u8,
    width: u32,
    height: u32,
}

impl SnapshotImage {
    pub fn from_png(png_bytes: &[u8]) -> Option<Self> {
        let img = image::load_from_memory_with_format(png_bytes, image::ImageFormat::Png).ok()?;
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        if width == 0 || height == 0 {
            return None;
        }
        let (bitmap, ptr) = create_top_down_dib(width, height)?;
        let len = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        let dst = unsafe { std::slice::from_raw_parts_mut(ptr, len) };
        for (src_px, dst_px) in rgba
            .as_raw()
            .as_chunks::<4>()
            .0
            .iter()
            .zip(dst.as_chunks_mut::<4>().0.iter_mut())
        {
            *dst_px = [src_px[2], src_px[1], src_px[0], 255];
        }
        Some(Self {
            bitmap,
            bits: ptr as *const u8,
            width,
            height,
        })
    }

    pub fn from_premul_rgba(rgba: &[u8], width: u32, height: u32, _scale: f64) -> Option<Self> {
        let len = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        if width == 0 || height == 0 || rgba.len() < len {
            return None;
        }
        let (bitmap, ptr) = create_top_down_dib(width, height)?;
        let dst = unsafe { std::slice::from_raw_parts_mut(ptr, len) };
        for (src_px, dst_px) in rgba[..len]
            .as_chunks::<4>()
            .0
            .iter()
            .zip(dst.as_chunks_mut::<4>().0.iter_mut())
        {
            *dst_px = [src_px[2], src_px[1], src_px[0], 255];
        }
        Some(Self {
            bitmap,
            bits: ptr as *const u8,
            width,
            height,
        })
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn bgra_bytes(&self) -> &[u8] {
        let len = (self.width as usize) * (self.height as usize) * 4;
        unsafe { std::slice::from_raw_parts(self.bits, len) }
    }

    pub fn hbitmap(&self) -> HBITMAP {
        self.bitmap
    }

    pub fn is_uniform(&self) -> bool {
        let bytes = self.bgra_bytes();
        if bytes.len() < 4 {
            return true;
        }
        let first = &bytes[0..3];
        let total_px = (self.width as usize).saturating_mul(self.height as usize);
        let step = (total_px / 64).max(1);
        let mut idx = 0usize;
        while idx < total_px {
            let off = idx * 4;
            if &bytes[off..off + 3] != first {
                return false;
            }
            idx += step;
        }
        true
    }
}

impl Drop for SnapshotImage {
    fn drop(&mut self) {
        if !self.bitmap.is_invalid() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(self.bitmap.0));
            }
            self.bitmap = HBITMAP::default();
            self.bits = null_mut();
        }
    }
}

pub fn create_top_down_dib(width: u32, height: u32) -> Option<(HBITMAP, *mut u8)> {
    if width == 0 || height == 0 {
        return None;
    }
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
    let mut bits: *mut c_void = null_mut();
    let bitmap =
        unsafe { CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) }.ok()?;
    if bits.is_null() {
        unsafe {
            let _ = DeleteObject(HGDIOBJ(bitmap.0));
        }
        return None;
    }
    Some((bitmap, bits.cast::<u8>()))
}

pub fn paint_hdc(
    hdc: HDC,
    dst_w: i32,
    dst_h: i32,
    img: Option<&SnapshotImage>,
    bg: (u8, u8, u8, u8),
) {
    if dst_w <= 0 || dst_h <= 0 {
        return;
    }
    let color = COLORREF(u32::from(bg.0) | (u32::from(bg.1) << 8) | (u32::from(bg.2) << 16));
    let full = RECT {
        left: 0,
        top: 0,
        right: dst_w,
        bottom: dst_h,
    };
    unsafe {
        let brush = CreateSolidBrush(color);
        let _ = FillRect(hdc, &full, brush);
        let _ = DeleteObject(HGDIOBJ(brush.0));
    }
    let Some(img) = img else {
        return;
    };
    let (ox, oy, fw, fh) = fit_rect(img.width, img.height, dst_w as u32, dst_h as u32);
    if fw <= 0 || fh <= 0 {
        return;
    }
    unsafe {
        let mem_dc = CreateCompatibleDC(Some(hdc));
        if mem_dc.is_invalid() {
            return;
        }
        let prev = SelectObject(mem_dc, HGDIOBJ(img.hbitmap().0));
        if fw == img.width as i32 && fh == img.height as i32 {
            let _ = BitBlt(hdc, ox, oy, fw, fh, Some(mem_dc), 0, 0, SRCCOPY);
        } else {
            let _ = SetStretchBltMode(hdc, HALFTONE);
            let _ = SetBrushOrgEx(hdc, 0, 0, None);
            let _ = StretchBlt(
                hdc,
                ox,
                oy,
                fw,
                fh,
                Some(mem_dc),
                0,
                0,
                img.width as i32,
                img.height as i32,
                SRCCOPY,
            );
        }
        SelectObject(mem_dc, prev);
        let _ = DeleteDC(mem_dc);
    }
}

pub fn set_dwm_iconic_attrs(hwnd: HWND, enabled: bool) {
    let flag: i32 = i32::from(enabled);
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_FORCE_ICONIC_REPRESENTATION,
            (&flag as *const i32).cast::<c_void>(),
            size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_HAS_ICONIC_BITMAP,
            (&flag as *const i32).cast::<c_void>(),
            size_of::<i32>() as u32,
        );
        if enabled {
            let _ = DwmInvalidateIconicBitmaps(hwnd);
        }
    }
}

pub fn send_dwm_thumbnail(
    hwnd: HWND,
    max_w: u32,
    max_h: u32,
    img: Option<&SnapshotImage>,
    bg: (u8, u8, u8, u8),
) {
    let (tw, th) = match img {
        Some(snap) => {
            let (_, _, fw, fh) = fit_rect(snap.width, snap.height, max_w.max(1), max_h.max(1));
            (fw.max(1) as u32, fh.max(1) as u32)
        }
        None => (max_w.max(1), max_h.max(1)),
    };
    let Some((hbmp, ptr)) = create_top_down_dib(tw, th) else {
        return;
    };
    let dst = unsafe { std::slice::from_raw_parts_mut(ptr, (tw as usize) * (th as usize) * 4) };
    match img {
        Some(snap) => {
            scale_bgra_aspect_fit(snap.bgra_bytes(), snap.width, snap.height, dst, tw, th, bg)
        }
        None => scale_bgra_aspect_fit(&[], 0, 0, dst, tw, th, bg),
    }
    unsafe {
        let _ = DwmSetIconicThumbnail(hwnd, hbmp, 0);
        let _ = DeleteObject(HGDIOBJ(hbmp.0));
    }
}

pub fn send_dwm_live_preview(hwnd: HWND, img: Option<&SnapshotImage>, bg: (u8, u8, u8, u8)) {
    let mut rect = RECT::default();
    let (cw, ch) = if unsafe { GetClientRect(hwnd, &mut rect) }.is_ok()
        && rect.right > rect.left
        && rect.bottom > rect.top
    {
        (
            (rect.right - rect.left) as u32,
            (rect.bottom - rect.top) as u32,
        )
    } else if let Some(snap) = img {
        (snap.width, snap.height)
    } else {
        return;
    };
    let Some((hbmp, ptr)) = create_top_down_dib(cw, ch) else {
        return;
    };
    let len = (cw as usize) * (ch as usize) * 4;
    let dst = unsafe { std::slice::from_raw_parts_mut(ptr, len) };
    match img {
        Some(snap) if snap.width == cw && snap.height == ch => unsafe {
            copy_nonoverlapping(snap.bits, ptr, len);
        },
        Some(snap) => {
            scale_bgra_aspect_fit(snap.bgra_bytes(), snap.width, snap.height, dst, cw, ch, bg)
        }
        None => scale_bgra_aspect_fit(&[], 0, 0, dst, cw, ch, bg),
    }
    unsafe {
        let _ = DwmSetIconicLivePreviewBitmap(hwnd, hbmp, None, 0);
        let _ = DeleteObject(HGDIOBJ(hbmp.0));
    }
}

pub fn read_stream_bytes(stream: &IStream) -> Option<Vec<u8>> {
    let mut stat = STATSTG::default();
    unsafe { stream.Stat(&mut stat, STATFLAG_NONAME) }.ok()?;
    let size = usize::try_from(stat.cbSize).ok()?;
    if size == 0 || size > MAX_SNAPSHOT_BYTES {
        return None;
    }
    unsafe { stream.Seek(0, STREAM_SEEK_SET, None) }.ok()?;
    let mut buf = vec![0u8; size];
    let mut offset = 0usize;
    while offset < size {
        let mut read = 0u32;
        let rem = (size - offset).min(u32::MAX as usize) as u32;
        let hr = unsafe {
            stream.Read(
                buf.as_mut_ptr().add(offset).cast::<c_void>(),
                rem,
                Some(&mut read),
            )
        };
        if hr.is_err() || read == 0 {
            break;
        }
        offset += read as usize;
    }
    buf.truncate(offset);
    (!buf.is_empty()).then_some(buf)
}
