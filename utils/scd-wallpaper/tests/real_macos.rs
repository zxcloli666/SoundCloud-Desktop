#[cfg(target_os = "macos")]
mod common;

#[cfg(target_os = "macos")]
fn main() {
    if std::env::args().any(|arg| arg == "--ignored" || arg == "--include-ignored") {
        macos::macos_desktop_wallpaper_reads_main_screen_via_nsworkspace();
        println!("test macos_desktop_wallpaper_reads_main_screen_via_nsworkspace ... ok");
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
mod macos {
    use super::common::Harness;
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSScreen, NSWorkspace};
    use scd_wallpaper::WallpaperConfig;

    pub fn macos_desktop_wallpaper_reads_main_screen_via_nsworkspace() {
        let mtm = MainThreadMarker::new().expect("the real macOS session runs on the main thread");
        let expected = NSScreen::mainScreen(mtm).and_then(|screen| {
            NSWorkspace::sharedWorkspace()
                .desktopImageURLForScreen(&screen)?
                .to_file_path()
        });

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async move {
            let harness = Harness::new(WallpaperConfig::system());
            let supported_file = expected.as_ref().is_some_and(|path| {
                path.is_file()
                    && path
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .is_some_and(|ext| {
                            matches!(
                                ext.to_ascii_lowercase().as_str(),
                                "jpg"
                                    | "jpeg"
                                    | "png"
                                    | "gif"
                                    | "webp"
                                    | "bmp"
                                    | "avif"
                                    | "heic"
                                    | "jxl"
                                    | "tif"
                                    | "tiff"
                            )
                        })
            });

            let outcome = harness.wallpaper.follow_desktop(true).await;
            if supported_file {
                let state = outcome.expect("supported macOS wallpaper file should cache");
                assert!(state.following_desktop);
                assert!(state.desktop_available);
                let name = state.name.expect("cached desktop wallpaper name");
                assert!(name.starts_with("desktop_"));
                let cached = harness
                    .dir
                    .path()
                    .join("cache")
                    .join("wallpapers")
                    .join(&name);
                assert!(cached.is_file());
                harness.wallpaper.follow_desktop(false).await.unwrap();
            } else {
                assert!(outcome.is_err());
                assert!(!harness.wallpaper.state().desktop_available);
            }
        });
    }
}
