#[cfg(target_os = "macos")]
fn main() {
    if std::env::args().any(|arg| arg == "--ignored" || arg == "--include-ignored") {
        macos::macos_tray_creates_ns_status_item_updates_icon_and_removes_on_shutdown();
        println!(
            "test macos_tray_creates_ns_status_item_updates_icon_and_removes_on_shutdown ... ok"
        );
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
mod macos {
    use std::path::Path;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
    use objc2_foundation::{NSDate, NSRunLoop};
    use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
    use scd_tray::{TrayBackend, TrayConfig, TrayHandle, TrayRect};

    pub fn macos_tray_creates_ns_status_item_updates_icon_and_removes_on_shutdown() {
        let mtm = MainThreadMarker::new().expect("the real macOS session runs on the main thread");
        let app_kit = NSApplication::sharedApplication(mtm);
        app_kit.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
        app_kit.finishLaunching();

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async move {
            let (_dir, _app, handle) = boot_system_tray();
            let _cleanup = TrayCleanup(handle.clone());

            let status = handle.status();
            assert!(status.available, "status={status:?}");
            assert_eq!(status.backend, TrayBackend::Native);

            let rect = laid_out_rect(&handle);
            assert!(rect.width > 0 && rect.height > 0, "rect={rect:?}");

            handle.set_unread(true);
            handle.set_tooltip("Track - Artist");
            handle.set_bar_title(Some("SC"));
            handle.set_bar_title(None);
            handle.set_unread(false);

            handle.shutdown();
            assert!(handle.icon_rect().is_none());
        });
    }

    fn laid_out_rect(handle: &TrayHandle) -> TrayRect {
        let run_loop = NSRunLoop::currentRunLoop();
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            let rect = handle
                .icon_rect()
                .expect("NSStatusItem must have a button window");
            if rect.width > 0 && rect.height > 0 {
                return rect;
            }
            assert!(
                Instant::now() < end,
                "the menu bar never placed the status item: rect={rect:?}"
            );
            run_loop.runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.05));
        }
    }

    fn boot_system_tray() -> (tempfile::TempDir, App, TrayHandle) {
        let dir = tempfile::tempdir().unwrap();
        let config = Config {
            version: "0.1.0".into(),
            data_dir: dir.path().to_path_buf(),
            cache_dir: dir.path().join("cache"),
        };
        let ports = Ports {
            window: Arc::new(NoopWindow),
            opener: Arc::new(NoopOpener),
            picker: Arc::new(NoPicker),
        };
        let mut tray_config = TrayConfig::system();
        tray_config.on_main_thread(|job| job());
        let mut builder = App::builder(config, tokio::runtime::Handle::current(), ports);
        let handle = scd_tray::register(&mut builder, tray_config, |_| {});
        (dir, builder.build(), handle)
    }

    struct TrayCleanup(TrayHandle);

    impl Drop for TrayCleanup {
        fn drop(&mut self) {
            self.0.shutdown();
        }
    }

    struct NoopWindow;

    impl Window for NoopWindow {
        fn minimize(&self) -> Result<(), PortError> {
            Ok(())
        }
        fn toggle_maximize(&self) -> Result<(), PortError> {
            Ok(())
        }
        fn close(&self) -> Result<(), PortError> {
            Ok(())
        }
        fn start_drag(&self) -> Result<(), PortError> {
            Ok(())
        }
        fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
            Ok(())
        }
        fn is_fullscreen(&self) -> Result<bool, PortError> {
            Ok(false)
        }
    }

    struct NoopOpener;

    impl Opener for NoopOpener {
        fn open_url(&self, _: &str) -> Result<(), PortError> {
            Ok(())
        }
        fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
            Ok(())
        }
    }
}
