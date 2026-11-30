use std::ffi::c_int;

use image::RgbaImage;
use objc2::{AllocAnyThread, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSImage};
use objc2_foundation::NSData;

use crate::driver::IconDriver;
use crate::picture::{self, DOCK_INNER, DOCK_SIZE};
use crate::platform::MainThread;

unsafe extern "C" {
    fn pthread_main_np() -> c_int;
}

fn is_main_thread() -> bool {
    unsafe { pthread_main_np() != 0 }
}

struct MacDriver {
    dispatch: Option<MainThread>,
}

impl IconDriver for MacDriver {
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

pub(crate) fn create(dispatch: Option<MainThread>) -> Box<dyn IconDriver> {
    Box::new(MacDriver { dispatch })
}

fn dock_png(chosen: &RgbaImage) -> Result<Vec<u8>, String> {
    let framed = picture::with_margin(chosen, DOCK_SIZE, DOCK_INNER);
    picture::encode(&framed).map_err(|error| error.to_string())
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
