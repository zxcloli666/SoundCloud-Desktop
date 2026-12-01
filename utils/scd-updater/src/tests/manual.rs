use crate::flatpak::FlatpakScope;
use crate::kind::InstallKind;
use crate::manual::{build, commands, hint, pick};
use crate::release::GithubAsset;
use crate::status::UpdaterInfo;

const NAMES: [&str; 13] = [
    "soundcloud-desktop_9.2.0_x64-setup.exe",
    "soundcloud-desktop_9.2.0_x64_en-US.msi",
    "soundcloud-desktop-9.2.0-portable.exe",
    "soundcloud-desktop_9.2.0_aarch64.dmg",
    "soundcloud-desktop_9.2.0_x64.dmg",
    "soundcloud-desktop_9.2.0_amd64.AppImage",
    "soundcloud-desktop_9.2.0_aarch64.AppImage",
    "soundcloud-desktop_9.2.0_amd64.deb",
    "soundcloud-desktop_9.2.0_arm64.deb",
    "soundcloud-desktop-9.2.0-1.x86_64.rpm",
    "soundcloud-desktop-9.2.0-1.aarch64.rpm",
    "soundcloud-desktop.flatpak",
    "latest.json",
];

fn assets() -> Vec<GithubAsset> {
    NAMES
        .iter()
        .map(|name| GithubAsset {
            name: (*name).to_owned(),
            browser_download_url: format!("https://github.com/x/y/releases/download/v9.2.0/{name}"),
            size: 1,
        })
        .collect()
}

fn picked(kind: InstallKind, os: &str, arch: &str) -> Option<String> {
    pick(&assets(), kind, os, arch).map(|asset| asset.name.clone())
}

#[test]
fn picks_the_asset_for_each_install() {
    let cases = [
        (InstallKind::Nsis, "windows", "x86_64", Some(NAMES[0])),
        (InstallKind::Msi, "windows", "x86_64", Some(NAMES[1])),
        (InstallKind::Portable, "windows", "x86_64", Some(NAMES[2])),
        (InstallKind::Source, "windows", "x86_64", Some(NAMES[0])),
        (InstallKind::MacApp, "macos", "aarch64", Some(NAMES[3])),
        (InstallKind::MacApp, "macos", "x86_64", Some(NAMES[4])),
        (InstallKind::Source, "macos", "aarch64", Some(NAMES[3])),
        (InstallKind::AppImage, "linux", "x86_64", Some(NAMES[5])),
        (InstallKind::AppImage, "linux", "aarch64", Some(NAMES[6])),
        (InstallKind::Deb, "linux", "x86_64", Some(NAMES[7])),
        (InstallKind::Deb, "linux", "aarch64", Some(NAMES[8])),
        (InstallKind::Rpm, "linux", "x86_64", Some(NAMES[9])),
        (InstallKind::Rpm, "linux", "aarch64", Some(NAMES[10])),
        (InstallKind::Flatpak, "linux", "x86_64", Some(NAMES[11])),
        (InstallKind::Aur, "linux", "x86_64", None),
        (InstallKind::Source, "linux", "x86_64", None),
    ];
    for (kind, os, arch, name) in cases {
        assert_eq!(
            picked(kind, os, arch).as_deref(),
            name,
            "{kind:?} {os} {arch}"
        );
    }
}

#[test]
fn msi_needs_a_language_tail() {
    let asset = |name: &str| GithubAsset {
        name: name.to_owned(),
        browser_download_url: "https://a.test/x".to_owned(),
        size: 0,
    };
    let only = |name: &str| pick(&[asset(name)], InstallKind::Msi, "windows", "x86_64").is_some();
    assert!(only("app_1.0.0_x64_en-US.msi"));
    assert!(!only("app_1.0.0_x64_.msi"));
    assert!(!only("app_1.0.0_x64_en US.msi"));
    assert!(!only("app_1.0.0_x64-setup.exe"));
}

#[test]
fn hints_per_install() {
    assert_eq!(hint(InstallKind::Nsis, "windows"), "update.hintInstaller");
    assert_eq!(hint(InstallKind::Source, "windows"), "update.hintInstaller");
    assert_eq!(
        hint(InstallKind::Portable, "windows"),
        "update.hintPortable"
    );
    assert_eq!(hint(InstallKind::Source, "macos"), "update.hintMac");
    assert_eq!(hint(InstallKind::AppImage, "linux"), "update.hintAppImage");
    assert_eq!(hint(InstallKind::Deb, "linux"), "update.hintDeb");
    assert_eq!(hint(InstallKind::Rpm, "linux"), "update.hintRpm");
    assert_eq!(hint(InstallKind::Aur, "linux"), "update.hintAur");
    assert_eq!(hint(InstallKind::Flatpak, "linux"), "update.hintFlatpak");
    assert_eq!(hint(InstallKind::Source, "linux"), "update.hintSource");
}

#[test]
fn package_manager_commands() {
    assert_eq!(
        commands(InstallKind::Aur, None, None),
        ["yay -Syu soundcloud-bin"]
    );
    assert_eq!(
        commands(
            InstallKind::Flatpak,
            Some(FlatpakScope::User),
            Some("a.flatpak")
        ),
        [
            "flatpak update io.github.zxcloli666.SoundcloudDesktop",
            "flatpak install --user --reinstall a.flatpak",
        ]
    );
    assert_eq!(
        commands(InstallKind::Flatpak, Some(FlatpakScope::System), None)[1],
        "flatpak install --system --reinstall soundcloud-desktop.flatpak"
    );
    assert_eq!(
        commands(InstallKind::Flatpak, None, None)[1],
        "flatpak install --reinstall soundcloud-desktop.flatpak"
    );
    assert_eq!(
        commands(InstallKind::Deb, None, Some("a.deb")),
        ["sudo apt install ./a.deb"]
    );
    assert_eq!(
        commands(InstallKind::Rpm, None, Some("a.rpm")),
        ["sudo dnf install ./a.rpm"]
    );
    assert_eq!(
        commands(InstallKind::AppImage, None, Some("a.AppImage")),
        ["chmod +x a.AppImage"]
    );
    assert!(commands(InstallKind::Deb, None, None).is_empty());
    assert!(commands(InstallKind::Nsis, None, Some("a.exe")).is_empty());
}

#[test]
fn manual_download_goes_through_the_mirror() {
    let info = UpdaterInfo {
        os: "linux".to_owned(),
        arch: "x86_64".to_owned(),
        kind: InstallKind::Deb,
        self_update: false,
        flatpak_scope: None,
    };
    let manual = build(
        &info,
        &assets(),
        "https://m.test",
        Some("https://m.test/page".to_owned()),
    );
    let download = manual.download.unwrap();
    assert_eq!(download.name, NAMES[7]);
    assert!(download.url.starts_with("https://m.test/x-target/"));
    assert_eq!(
        manual.commands,
        [format!("sudo apt install ./{}", NAMES[7])]
    );
    assert_eq!(manual.hint, "update.hintDeb");
    assert_eq!(manual.downloads, "https://getsoundcloud.app/download");
    assert_eq!(manual.page.as_deref(), Some("https://m.test/page"));
}
