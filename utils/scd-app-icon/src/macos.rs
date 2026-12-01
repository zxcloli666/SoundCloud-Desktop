use std::ffi::c_int;

use image::RgbaImage;
use image::imageops;
use objc2::{AllocAnyThread, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSImage};
use objc2_foundation::NSData;

use crate::platform::{MainThread, Platform};

const DOCK_SIZE: u32 = 512;
const DOCK_INNER: u32 = 412;

unsafe extern "C" {
    fn pthread_main_np() -> c_int;
}

fn is_main_thread() -> bool {
    unsafe { pthread_main_np() != 0 }
}

struct MacDriver {
    dispatch: Option<MainThread>,
}

impl Platform for MacDriver {
    fn apply(&self, icon: Option<&RgbaImage>) -> Result<(), String> {
        let png = icon.map(dock_png).transpose()?;
        if is_main_thread() {
            set_dock(png.as_deref());
            return Ok(());
        }
        let Some(dispatch) = &self.dispatch else {
            tracing::debug!("skipping macos dock icon update without main thread dispatcher");
            return Ok(());
        };
        dispatch(Box::new(move || set_dock(png.as_deref())));
        Ok(())
    }
}

pub(crate) fn create(dispatch: Option<MainThread>) -> Box<dyn Platform> {
    Box::new(MacDriver { dispatch })
}

fn dock_png(chosen: &RgbaImage) -> Result<Vec<u8>, String> {
    let framed = with_margin(chosen, DOCK_SIZE, DOCK_INNER);
    sc_app_icon::encode(&framed).map_err(|error| error.to_string())
}

fn set_dock(png: Option<&[u8]>) {
    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    let image = match png {
        Some(bytes) => {
            let Some(image) = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(bytes))
            else {
                tracing::warn!("macos NSImage failed to decode dock icon");
                return;
            };
            Some(image)
        }
        None => None,
    };
    unsafe {
        NSApplication::sharedApplication(main_thread).setApplicationIconImage(image.as_deref());
    }
}

fn with_margin(picture: &RgbaImage, size: u32, inner: u32) -> RgbaImage {
    let mut canvas = RgbaImage::new(size, size);
    let offset = i64::from((size - inner) / 2);
    imageops::replace(
        &mut canvas,
        &sc_app_icon::fit(picture, inner),
        offset,
        offset,
    );
    canvas
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use super::*;

    #[test]
    fn the_margin_is_transparent_and_the_picture_is_centered() {
        let red = RgbaImage::from_pixel(8, 8, Rgba([255, 0, 0, 255]));
        let framed = with_margin(&red, 100, 80);
        assert_eq!(framed.get_pixel(9, 50).0[3], 0);
        assert_eq!(framed.get_pixel(10, 50).0, [255, 0, 0, 255]);
        assert_eq!(framed.get_pixel(89, 50).0, [255, 0, 0, 255]);
        assert_eq!(framed.get_pixel(90, 50).0[3], 0);
    }
}
