#![cfg(target_os = "linux")]

use std::sync::Arc;

use image::{Rgba, RgbaImage};
use sc_app_icon::{AppIconPersistence, DEFAULT, Icon};
use scd_app_icon::AppIconConfig;

const SIZES: [u32; 6] = [32, 48, 64, 128, 256, 512];

#[test]
#[ignore = "real OS session, CI step Real OS session"]
fn linux_app_icon_writes_removes_hicolor_icons_and_skips_in_flatpak() {
    let dir = tempfile::tempdir().unwrap();
    let xdg_data = dir.path().join("xdg-data");
    unsafe {
        std::env::set_var("XDG_DATA_HOME", &xdg_data);
        std::env::remove_var("FLATPAK_ID");
        std::env::remove_var("APPIMAGE");
    }

    let drivers = AppIconConfig::system().build(dir.path().to_path_buf());
    assert_eq!(drivers.driver.persistence(), AppIconPersistence::Persistent);
    let custom = Arc::new(RgbaImage::from_pixel(128, 128, Rgba([255, 85, 0, 255])));
    drivers
        .driver
        .apply(&Icon::Custom {
            image: Arc::clone(&custom),
        })
        .unwrap();

    assert!(xdg_data.join("icons/hicolor/index.theme").is_file());
    for size in SIZES {
        let path = xdg_data
            .join("icons")
            .join("hicolor")
            .join(format!("{size}x{size}"))
            .join("apps")
            .join("soundcloud-desktop.png");
        let bytes = std::fs::read(&path).unwrap();
        let decoded = sc_app_icon::decode(&bytes).unwrap();
        assert_eq!(decoded.dimensions(), (size, size));
    }

    drivers
        .driver
        .apply(&Icon::Preset {
            id: DEFAULT,
            image: Arc::clone(&custom),
        })
        .unwrap();
    for size in SIZES {
        let path = xdg_data
            .join("icons")
            .join("hicolor")
            .join(format!("{size}x{size}"))
            .join("apps")
            .join("soundcloud-desktop.png");
        assert!(!path.exists());
    }

    unsafe {
        std::env::set_var("FLATPAK_ID", "io.github.zxcloli666.SoundcloudDesktop");
    }
    assert_eq!(
        drivers.driver.persistence(),
        AppIconPersistence::SandboxManaged
    );
    drivers
        .driver
        .apply(&Icon::Custom { image: custom })
        .unwrap();
    for size in SIZES {
        let path = xdg_data
            .join("icons")
            .join("hicolor")
            .join(format!("{size}x{size}"))
            .join("apps")
            .join("soundcloud-desktop.png");
        assert!(!path.exists());
    }
    unsafe {
        std::env::remove_var("FLATPAK_ID");
    }
}
