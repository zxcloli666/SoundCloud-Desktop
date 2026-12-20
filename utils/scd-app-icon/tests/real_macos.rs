#[cfg(target_os = "macos")]
fn main() {
    if std::env::args().any(|arg| arg == "--ignored" || arg == "--include-ignored") {
        macos::macos_app_icon_sets_512px_application_icon_image_and_resets();
        println!("test macos_app_icon_sets_512px_application_icon_image_and_resets ... ok");
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
mod macos {
    use std::sync::Arc;

    use image::{Rgba, RgbaImage};
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;
    use sc_app_icon::{AppIconPersistence, DEFAULT, Icon};
    use scd_app_icon::AppIconConfig;

    pub fn macos_app_icon_sets_512px_application_icon_image_and_resets() {
        let mtm = MainThreadMarker::new().expect("the real macOS session runs on the main thread");
        let app = NSApplication::sharedApplication(mtm);
        let _cleanup = AppIconCleanup { mtm };

        let dir = tempfile::tempdir().unwrap();
        let drivers = AppIconConfig::system().build(dir.path().to_path_buf());
        assert_eq!(
            drivers.driver.persistence(),
            AppIconPersistence::RuntimeOnly
        );
        let custom = Arc::new(RgbaImage::from_pixel(64, 64, Rgba([255, 85, 0, 255])));

        drivers
            .driver
            .apply(&Icon::Custom {
                image: Arc::clone(&custom),
            })
            .unwrap();

        let image = app
            .applicationIconImage()
            .expect("applicationIconImage must be set");
        let size = image.size();
        assert!((size.width - 512.0).abs() < 1.0, "width={}", size.width);
        assert!((size.height - 512.0).abs() < 1.0, "height={}", size.height);

        drivers
            .driver
            .apply(&Icon::Preset {
                id: DEFAULT,
                image: custom,
            })
            .unwrap();
    }

    struct AppIconCleanup {
        mtm: MainThreadMarker,
    }

    impl Drop for AppIconCleanup {
        fn drop(&mut self) {
            unsafe {
                NSApplication::sharedApplication(self.mtm).setApplicationIconImage(None);
            }
        }
    }
}
