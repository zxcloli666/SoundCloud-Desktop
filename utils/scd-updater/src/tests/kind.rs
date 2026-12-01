use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use crate::flatpak::{FlatpakScope, scope_from_info};
use crate::kind::{
    InstallKind, LinuxProbe, classify_linux, classify_macos, classify_windows, install_path,
};
use crate::mirror::{mirrored, origin_of};

#[test]
fn windows_installer_layouts() {
    let roots = vec!["C:\\Program Files".to_string()];
    let nsis =
        Path::new("C:\\Users\\me\\AppData\\Local\\soundcloud-desktop\\soundcloud-desktop.exe");
    let msi = Path::new("C:\\Program Files\\soundcloud-desktop\\soundcloud-desktop.exe");
    let portable = Path::new("D:\\apps\\soundcloud-desktop-portable.exe");
    assert_eq!(classify_windows(nsis, true, &roots), InstallKind::Nsis);
    assert_eq!(classify_windows(msi, false, &roots), InstallKind::Msi);
    assert_eq!(
        classify_windows(portable, false, &roots),
        InstallKind::Portable
    );
    assert_eq!(classify_windows(msi, false, &[]), InstallKind::Portable);
}

#[test]
fn macos_bundle_detection() {
    let bundled =
        Path::new("/Applications/soundcloud-desktop.app/Contents/MacOS/soundcloud-desktop");
    let loose = Path::new("/Users/me/src/target/release/soundcloud-desktop");
    assert_eq!(classify_macos(bundled), InstallKind::MacApp);
    assert_eq!(classify_macos(loose), InstallKind::Source);
    assert_eq!(
        install_path(InstallKind::MacApp, bundled),
        Path::new("/Applications/soundcloud-desktop.app")
    );
}

#[test]
fn linux_channels() {
    let system = Path::new("/usr/bin/soundcloud-desktop");
    let home = Path::new(
        "/home/pi/SoundCloud-Desktop/desktop/src-tauri/target/release/soundcloud-desktop",
    );
    let flatpak = LinuxProbe {
        flatpak: true,
        ..LinuxProbe::default()
    };
    assert_eq!(
        classify_linux(Path::new("/app/bin/soundcloud-desktop"), &flatpak),
        InstallKind::Flatpak
    );
    let appimage = LinuxProbe {
        appimage: true,
        ..LinuxProbe::default()
    };
    assert_eq!(
        classify_linux(
            Path::new("/tmp/.mount_x/usr/bin/soundcloud-desktop"),
            &appimage
        ),
        InstallKind::AppImage
    );
    let deb = LinuxProbe {
        dpkg_entry: true,
        rpm: true,
        ..LinuxProbe::default()
    };
    assert_eq!(classify_linux(system, &deb), InstallKind::Deb);
    let aur = LinuxProbe {
        pacman: true,
        ..LinuxProbe::default()
    };
    assert_eq!(classify_linux(system, &aur), InstallKind::Aur);
    let rpm = LinuxProbe {
        rpm: true,
        ..LinuxProbe::default()
    };
    assert_eq!(classify_linux(system, &rpm), InstallKind::Rpm);
    assert_eq!(classify_linux(home, &deb), InstallKind::Source);
    assert_eq!(
        classify_linux(system, &LinuxProbe::default()),
        InstallKind::Source
    );
}

#[test]
fn only_bundles_the_updater_can_replace_self_update() {
    assert!(InstallKind::Nsis.self_updatable());
    assert!(InstallKind::Msi.self_updatable());
    assert!(InstallKind::MacApp.self_updatable());
    assert!(InstallKind::AppImage.self_updatable());
    assert!(!InstallKind::Portable.self_updatable());
    assert!(!InstallKind::Deb.self_updatable());
    assert!(!InstallKind::Rpm.self_updatable());
    assert!(!InstallKind::Aur.self_updatable());
    assert!(!InstallKind::Flatpak.self_updatable());
    assert!(!InstallKind::Source.self_updatable());
}

#[test]
fn reads_the_flatpak_scope_from_the_app_path() {
    let user = "[Application]\nname=io.github.x\n\n[Instance]\napp-path=/home/me/.local/share/flatpak/app/io.github.x/x86_64/stable/abc/files\n";
    let system = "[Instance]\ninstance-id=1\napp-path=/var/lib/flatpak/app/io.github.x/x86_64/stable/abc/files\n";
    assert_eq!(scope_from_info(user), Some(FlatpakScope::User));
    assert_eq!(scope_from_info(system), Some(FlatpakScope::System));
}

#[test]
fn missing_flatpak_instance_path_has_no_scope() {
    assert_eq!(scope_from_info("[Application]\napp-path=/x\n"), None);
    assert_eq!(scope_from_info(""), None);
}

#[test]
fn decodes_the_mirrored_github_url() {
    let origin = "https://github.com/zxcloli666/SoundCloud-Desktop/releases/latest/download/app_1.0.0_x64-setup.exe";
    let mirror = format!(
        "https://images.scnative.dev/x-target/{}",
        STANDARD.encode(origin)
    );
    assert_eq!(origin_of(&mirror).as_deref(), Some(origin));
    assert_eq!(mirrored("https://images.scnative.dev/", origin), mirror);
}

#[test]
fn plain_urls_have_no_origin() {
    assert!(origin_of("https://github.com/a/b/releases/latest/download/latest.json").is_none());
    assert!(origin_of("https://images.scnative.dev/x-target/not*base64").is_none());
    assert!(origin_of("not a url").is_none());
}
