#[cfg(target_os = "macos")]
fn main() {
    if std::env::args().any(|arg| arg == "--ignored" || arg == "--include-ignored") {
        macos::macos_dock_tile_badge_label_updates_and_clears();
        println!("test macos_dock_tile_badge_label_updates_and_clears ... ok");
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
mod macos {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;
    use sc_notify::{Badge, BadgeState};
    use scd_badge::{BadgeConfig, BadgeHandle};

    pub fn macos_dock_tile_badge_label_updates_and_clears() {
        let mtm = MainThreadMarker::new().expect("the real macOS session runs on the main thread");
        let app = NSApplication::sharedApplication(mtm);
        let _cleanup = DockBadgeCleanup { mtm };

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let handle = BadgeHandle::new(BadgeConfig::system(), rt.handle().clone());

        let seven = BadgeState::from_counts(7, 0);
        handle.set(seven);
        assert_eq!(dock_label(&app).as_deref(), seven.label().as_deref());
        assert_eq!(dock_label(&app).as_deref(), Some("7"));

        let many = BadgeState::from_counts(120, 1);
        handle.set(many);
        assert_eq!(dock_label(&app).as_deref(), many.label().as_deref());

        handle.clear();
        assert!(dock_label(&app).as_deref().is_none_or(str::is_empty));
        handle.shutdown();
    }

    fn dock_label(app: &NSApplication) -> Option<String> {
        app.dockTile().badgeLabel().map(|label| label.to_string())
    }

    struct DockBadgeCleanup {
        mtm: MainThreadMarker,
    }

    impl Drop for DockBadgeCleanup {
        fn drop(&mut self) {
            NSApplication::sharedApplication(self.mtm)
                .dockTile()
                .setBadgeLabel(None);
        }
    }
}
