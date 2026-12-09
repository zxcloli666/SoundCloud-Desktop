#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;

use scd_instance::{InstanceConfig, register_scheme};

#[test]
#[ignore = "real OS session, CI step Real OS session"]
fn linux_scheme_registration_installs_desktop_entry_sets_xdg_mime_and_skips_in_flatpak() {
    let dir = tempfile::tempdir().unwrap();
    let xdg_data = dir.path().join("data");
    let xdg_config = dir.path().join("config");
    std::fs::create_dir_all(&xdg_data).unwrap();
    std::fs::create_dir_all(&xdg_config).unwrap();
    unsafe {
        std::env::set_var("XDG_DATA_HOME", &xdg_data);
        std::env::set_var("XDG_CONFIG_HOME", &xdg_config);
        std::env::remove_var("FLATPAK_ID");
        std::env::remove_var("APPIMAGE");
    }

    let mut config = InstanceConfig::system();
    config.exe = Some(PathBuf::from("/opt/soundcloud/soundcloud-desktop"));
    register_scheme(&config).unwrap();

    let desktop_file = xdg_data
        .join("applications")
        .join("soundcloud-desktop-handler.desktop");
    assert!(desktop_file.is_file());
    let text = std::fs::read_to_string(&desktop_file).unwrap();
    assert!(text.contains("MimeType=x-scheme-handler/sc;\n"));
    assert!(text.contains("Exec=\"/opt/soundcloud/soundcloud-desktop\" %u\n"));

    let validate = Command::new("desktop-file-validate")
        .arg(&desktop_file)
        .output()
        .expect("desktop-file-validate must run");
    assert!(
        validate.status.success(),
        "desktop-file-validate failed: {}",
        String::from_utf8_lossy(&validate.stderr)
    );

    let queried = Command::new("xdg-mime")
        .args(["query", "default", "x-scheme-handler/sc"])
        .output()
        .expect("xdg-mime must run");
    assert!(
        queried.status.success(),
        "xdg-mime query failed: {}",
        String::from_utf8_lossy(&queried.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&queried.stdout).trim(),
        "soundcloud-desktop-handler.desktop"
    );

    std::fs::remove_file(&desktop_file).unwrap();
    unsafe {
        std::env::set_var("FLATPAK_ID", "io.github.zxcloli666.SoundcloudDesktop");
    }
    register_scheme(&config).unwrap();
    assert!(!desktop_file.exists());
    unsafe {
        std::env::remove_var("FLATPAK_ID");
    }
}
