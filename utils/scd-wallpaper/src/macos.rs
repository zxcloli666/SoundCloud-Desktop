use std::ffi::c_int;
use std::path::PathBuf;

use objc2::MainThreadMarker;
use objc2_app_kit::{NSScreen, NSWorkspace};
use tokio::sync::oneshot;

use crate::reader::{DesktopReader, MainThread, Reading};

pub const FORMATS: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "webp", "bmp", "avif", "heic", "jxl", "tif", "tiff",
];

unsafe extern "C" {
    fn pthread_main_np() -> c_int;
}

fn is_main_thread() -> bool {
    unsafe { pthread_main_np() != 0 }
}

struct MacReader {
    dispatch: Option<MainThread>,
}

impl DesktopReader for MacReader {
    fn current(&self) -> Reading {
        let dispatch = self.dispatch.clone();
        Box::pin(async move {
            if is_main_thread() {
                return main_screen_image();
            }
            let dispatch = dispatch?;
            let (sender, receiver) = oneshot::channel();
            dispatch(Box::new(move || {
                let _ = sender.send(main_screen_image());
            }));
            receiver.await.ok().flatten()
        })
    }

    fn formats(&self) -> &'static [&'static str] {
        FORMATS
    }
}

pub(crate) fn create(dispatch: Option<MainThread>) -> Box<dyn DesktopReader> {
    Box::new(MacReader { dispatch })
}

fn main_screen_image() -> Option<PathBuf> {
    let mtm = MainThreadMarker::new()?;
    let screen = NSScreen::mainScreen(mtm).or_else(|| NSScreen::screens(mtm).firstObject())?;
    NSWorkspace::sharedWorkspace()
        .desktopImageURLForScreen(&screen)?
        .to_file_path()
}
