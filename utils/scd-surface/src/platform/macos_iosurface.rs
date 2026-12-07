use std::ptr;

use objc2::runtime::AnyObject;
use objc2_core_foundation::{CFDictionary, CFNumber, CFRetained, CFString};
use objc2_core_graphics::kCGColorSpaceSRGB;
use objc2_io_surface::{
    IOSurfaceLockOptions, IOSurfaceRef, kIOSurfaceAllocSize, kIOSurfaceBytesPerElement,
    kIOSurfaceBytesPerRow, kIOSurfaceColorSpace, kIOSurfaceHeight, kIOSurfacePixelFormat,
    kIOSurfaceWidth,
};
use objc2_quartz_core::{CALayer, CATransaction};
use scd_paint::Rect;

use crate::dirty::{PixelRect, copy_rgba_to_bgra_rect, distinct_rects, logical_damage_to_pixels};
use crate::types::SurfaceError;

const PIXEL_FORMAT_BGRA: i32 = i32::from_be_bytes(*b"BGRA");

#[derive(Default)]
pub(crate) struct IoSurfacePresenter {
    slots: Option<[CFRetained<IOSurfaceRef>; 2]>,
    front: usize,
    initialized: [bool; 2],
    width: u32,
    height: u32,
    prev_damage: Option<PixelRect>,
}

impl IoSurfacePresenter {
    pub(crate) fn present_rgba(
        &mut self,
        layer: &CALayer,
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
        if self.slots.is_none() || self.width != width || self.height != height {
            let a = create_io_surface(width, height)
                .ok_or_else(|| SurfaceError::Present("IOSurfaceCreate failed".into()))?;
            let b = create_io_surface(width, height)
                .ok_or_else(|| SurfaceError::Present("IOSurfaceCreate failed".into()))?;
            self.slots = Some([a, b]);
            self.front = 0;
            self.initialized = [false, false];
            self.width = width;
            self.height = height;
            self.prev_damage = None;
        }

        let back = 1 - self.front;
        let curr = logical_damage_to_pixels(damage, width, height, scale);
        let rects = if !self.initialized[back] {
            [Some(PixelRect::full(width, height)), None]
        } else {
            distinct_rects(curr, self.prev_damage)
        };

        let surf = &self.slots.as_ref().unwrap()[back];
        let lock_res = unsafe { surf.lock(IOSurfaceLockOptions::empty(), ptr::null_mut()) };
        if lock_res != 0 {
            return Err(SurfaceError::Present(format!(
                "IOSurfaceLock failed: {lock_res}"
            )));
        }

        let stride = surf.bytes_per_row();
        let total_bytes = stride * (height as usize);
        let base = surf.base_address().as_ptr().cast::<u8>();
        let dst = unsafe { std::slice::from_raw_parts_mut(base, total_bytes) };
        let mut copied = 0usize;
        for rect in rects.into_iter().flatten() {
            copied += copy_rgba_to_bgra_rect(rgba_premul, width, dst, stride, rect);
        }
        unsafe {
            surf.unlock(IOSurfaceLockOptions::empty(), ptr::null_mut());
        }

        CATransaction::begin();
        CATransaction::setDisableActions(true);
        layer.setContentsScale(scale.max(1.0));
        let ptr_ref: *const IOSurfaceRef = &**surf;
        let obj_ref: &AnyObject = unsafe { &*(ptr_ref.cast::<AnyObject>()) };
        unsafe {
            layer.setContents(Some(obj_ref));
        }
        CATransaction::commit();

        self.front = back;
        self.initialized[back] = true;
        self.prev_damage = Some(curr);
        Ok(copied)
    }
}

fn create_io_surface(width: u32, height: u32) -> Option<CFRetained<IOSurfaceRef>> {
    let bytes_per_row = ((width as usize) * 4 + 15) & !15;
    let alloc_size = bytes_per_row * (height as usize);
    let w_num = CFNumber::new_i32(width as i32);
    let h_num = CFNumber::new_i32(height as i32);
    let bpe_num = CFNumber::new_i32(4);
    let bpr_num = CFNumber::new_i32(bytes_per_row as i32);
    let sz_num = CFNumber::new_i32(alloc_size as i32);
    let fmt_num = CFNumber::new_i32(PIXEL_FORMAT_BGRA);

    let keys: [&CFString; 6] = unsafe {
        [
            kIOSurfaceWidth,
            kIOSurfaceHeight,
            kIOSurfaceBytesPerElement,
            kIOSurfaceBytesPerRow,
            kIOSurfaceAllocSize,
            kIOSurfacePixelFormat,
        ]
    };
    let vals: [&CFNumber; 6] = [&w_num, &h_num, &bpe_num, &bpr_num, &sz_num, &fmt_num];
    let dict = CFDictionary::from_slices(&keys, &vals);
    let surf = unsafe { IOSurfaceRef::new(dict.as_opaque()) }?;
    unsafe {
        surf.set_value(kIOSurfaceColorSpace, kCGColorSpaceSRGB.as_ref());
    }
    Some(surf)
}
