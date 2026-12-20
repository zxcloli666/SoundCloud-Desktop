use std::ffi::c_int;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use image::RgbaImage;
use image::imageops;
use objc2::{AllocAnyThread, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSImage, NSWorkspace, NSWorkspaceIconCreationOptions};
use objc2_foundation::{NSBundle, NSData, NSString};
use sc_app_icon::AppIconPersistence;

use crate::platform::{MainThread, Platform};

const DOCK_SIZE: u32 = 512;
const DOCK_INNER: u32 = 412;
const DISPATCH_TIMEOUT: Duration = Duration::from_secs(5);

const PERSIST_FULL: u8 = 0;
const PERSIST_RUNTIME_ONLY: u8 = 1;

unsafe extern "C" {
    fn pthread_main_np() -> c_int;
}

fn is_main_thread() -> bool {
    unsafe { pthread_main_np() != 0 }
}

struct MacDriver {
    dispatch: Option<MainThread>,
    bundle_path: Option<PathBuf>,
    persistence: Arc<AtomicU8>,
}

impl Platform for MacDriver {
    fn apply(&self, icon: &RgbaImage, is_default: bool) -> Result<(), String> {
        let png = if is_default {
            None
        } else {
            Some(dock_png(icon)?)
        };
        let bundle = self.bundle_path.clone();
        let persistence = Arc::clone(&self.persistence);
        let run = move || {
            let persistent = apply_on_main(png.as_deref(), bundle.as_deref());
            persistence.store(
                if persistent {
                    PERSIST_FULL
                } else {
                    PERSIST_RUNTIME_ONLY
                },
                Ordering::Relaxed,
            );
        };
        if is_main_thread() {
            run();
            return Ok(());
        }
        let Some(dispatch) = &self.dispatch else {
            tracing::debug!("skipping macos dock icon update without main thread dispatcher");
            return Ok(());
        };
        let (tx, rx) = mpsc::channel();
        dispatch(Box::new(move || {
            run();
            let _ = tx.send(());
        }));
        let _ = rx.recv_timeout(DISPATCH_TIMEOUT);
        Ok(())
    }

    fn persistence(&self) -> AppIconPersistence {
        if self.persistence.load(Ordering::Relaxed) == PERSIST_FULL {
            AppIconPersistence::Persistent
        } else {
            AppIconPersistence::RuntimeOnly
        }
    }
}

pub(crate) fn create(dispatch: Option<MainThread>) -> Box<dyn Platform> {
    let bundle_path = detect_app_bundle();
    let initial = if bundle_path.as_deref().is_some_and(is_bundle_writable) {
        PERSIST_FULL
    } else {
        PERSIST_RUNTIME_ONLY
    };
    Box::new(MacDriver {
        dispatch,
        bundle_path,
        persistence: Arc::new(AtomicU8::new(initial)),
    })
}

fn detect_app_bundle() -> Option<PathBuf> {
    let raw = NSBundle::mainBundle().bundlePath().to_string();
    let path = PathBuf::from(raw);
    let is_app = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("app"));
    (is_app && path.is_dir()).then_some(path)
}

fn is_bundle_writable(bundle: &Path) -> bool {
    let probe = bundle.join(format!(".scd-icon-probe-{}", std::process::id()));
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
    {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn dock_png(chosen: &RgbaImage) -> Result<Vec<u8>, String> {
    let framed = with_margin(chosen, DOCK_SIZE, DOCK_INNER);
    sc_app_icon::encode(&framed).map_err(|error| error.to_string())
}

fn apply_on_main(png: Option<&[u8]>, bundle: Option<&Path>) -> bool {
    let Some(main_thread) = MainThreadMarker::new() else {
        return false;
    };
    let image = match png {
        Some(bytes) => {
            let Some(image) = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(bytes))
            else {
                tracing::warn!("macos NSImage failed to decode dock icon");
                return false;
            };
            Some(image)
        }
        None => None,
    };

    let app = NSApplication::sharedApplication(main_thread);
    unsafe {
        app.setApplicationIconImage(image.as_deref());
    }
    app.dockTile().display();

    let Some(bundle_path) = bundle else {
        return false;
    };
    set_bundle_icon(bundle_path, image.as_deref())
}

fn set_bundle_icon(bundle_path: &Path, image: Option<&NSImage>) -> bool {
    let Some(path_str) = bundle_path.to_str() else {
        return false;
    };
    let ns_path = NSString::from_str(path_str);
    let workspace = NSWorkspace::sharedWorkspace();
    let ok =
        workspace.setIcon_forFile_options(image, &ns_path, NSWorkspaceIconCreationOptions::empty());
    if ok {
        workspace.noteFileSystemChanged_(&ns_path);
    } else {
        tracing::debug!(
            path = %bundle_path.display(),
            "macos NSWorkspace setIcon returned false; keeping runtime dock icon only"
        );
    }
    ok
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

    #[test]
    fn bundle_writability_detects_writable_dir() {
        let dir = tempfile::tempdir().unwrap();
        assert!(is_bundle_writable(dir.path()));
    }

    #[test]
    fn bundle_icon_sets_and_clears_custom_icon_file() {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path().join("Test.app");
        std::fs::create_dir_all(app.join("Contents")).unwrap();

        let png = dock_png(&RgbaImage::from_pixel(64, 64, Rgba([255, 85, 0, 255]))).unwrap();
        let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&png)).unwrap();

        assert!(set_bundle_icon(&app, Some(&image)));
        assert!(app.join("Icon\r").exists());

        assert!(set_bundle_icon(&app, None));
        assert!(!app.join("Icon\r").exists());
    }
}
