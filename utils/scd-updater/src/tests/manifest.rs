use semver::Version;

use crate::config::{MIRROR, UpdaterConfig};
use crate::kind::InstallKind;
use crate::manifest::{Manifest, newer, parse_version, targets};
use crate::mirror::{mirrored, origin_of};

const DOWNLOAD: &str = "https://github.com/zxcloli666/SoundCloud-Desktop/releases/latest/download";

const FILES: [(&str, &[&str]); 6] = [
    (
        "soundcloud-desktop_9.2.0_x64-setup.exe",
        &["windows-x86_64", "windows-x86_64-nsis"],
    ),
    (
        "soundcloud-desktop_9.2.0_x64_en-US.msi",
        &["windows-x86_64-msi"],
    ),
    (
        "soundcloud-desktop_9.2.0_amd64.AppImage",
        &["linux-x86_64", "linux-x86_64-appimage"],
    ),
    (
        "soundcloud-desktop_9.2.0_aarch64.AppImage",
        &["linux-aarch64", "linux-aarch64-appimage"],
    ),
    (
        "soundcloud-desktop_9.2.0_arm64.app.tar.gz",
        &["darwin-aarch64", "darwin-aarch64-app"],
    ),
    (
        "soundcloud-desktop_9.2.0_x64.app.tar.gz",
        &["darwin-x86_64", "darwin-x86_64-app"],
    ),
];

fn released() -> String {
    let mut platforms = serde_json::Map::new();
    for (file, keys) in FILES {
        let entry = serde_json::json!({
            "signature": format!("sig-{file}"),
            "url": mirrored(MIRROR, &format!("{DOWNLOAD}/{file}")),
        });
        for key in keys {
            platforms.insert((*key).to_owned(), entry.clone());
        }
    }
    serde_json::json!({
        "version": "9.2.0",
        "pub_date": "2026-11-30T10:00:00.000Z",
        "platforms": platforms,
    })
    .to_string()
}

fn picked(manifest: &Manifest, os: &str, arch: &str, kind: InstallKind) -> Option<String> {
    let platform = manifest.pick(&targets(os, arch, kind))?;
    let origin = origin_of(&platform.url)?;
    assert_eq!(
        platform.signature,
        format!("sig-{}", origin.rsplit('/').next()?)
    );
    Some(origin.rsplit('/').next()?.to_owned())
}

#[test]
fn every_released_platform_key_resolves() {
    let manifest = Manifest::parse(released().as_bytes()).unwrap();
    assert_eq!(manifest.version, Version::new(9, 2, 0));
    assert_eq!(manifest.date.as_deref(), Some("2026-11-30T10:00:00.000Z"));
    let cases = [
        ("windows", "x86_64", InstallKind::Nsis, FILES[0].0),
        ("windows", "x86_64", InstallKind::Msi, FILES[1].0),
        ("linux", "x86_64", InstallKind::AppImage, FILES[2].0),
        ("linux", "aarch64", InstallKind::AppImage, FILES[3].0),
        ("darwin", "aarch64", InstallKind::MacApp, FILES[4].0),
        ("darwin", "x86_64", InstallKind::MacApp, FILES[5].0),
    ];
    for (os, arch, kind, file) in cases {
        assert_eq!(
            picked(&manifest, os, arch, kind).as_deref(),
            Some(file),
            "{os}-{arch} {kind:?}"
        );
    }
    for (_, keys) in FILES {
        for key in keys {
            assert!(manifest.pick(&[(*key).to_owned()]).is_some(), "{key}");
        }
    }
    assert!(
        manifest
            .pick(&targets("windows", "aarch64", InstallKind::Nsis))
            .is_none()
    );
}

#[test]
fn bare_platform_key_is_the_fallback() {
    let json = r#"{"version":"9.2.0","platforms":{"linux-x86_64":{"url":"https://a.test/x.AppImage","signature":"s"}}}"#;
    let manifest = Manifest::parse(json.as_bytes()).unwrap();
    let keys = targets("linux", "x86_64", InstallKind::AppImage);
    assert_eq!(keys, ["linux-x86_64-appimage", "linux-x86_64"]);
    assert_eq!(
        manifest.pick(&keys).unwrap().url,
        "https://a.test/x.AppImage"
    );
    assert_eq!(
        targets("linux", "x86_64", InstallKind::Flatpak),
        ["linux-x86_64"]
    );
}

#[test]
fn dynamic_manifest_and_name_alias() {
    let json = r#"{"name":"v9.3.1","notes":"fixes","url":"https://a.test/x.exe","signature":"s"}"#;
    let manifest = Manifest::parse(json.as_bytes()).unwrap();
    assert_eq!(manifest.version, Version::new(9, 3, 1));
    assert_eq!(manifest.notes.as_deref(), Some("fixes"));
    assert_eq!(manifest.pick(&[]).unwrap().signature, "s");
}

#[test]
fn broken_manifests_are_refused() {
    let cases = [
        r#"{"version":"9.2.0"}"#,
        r#"{"version":"9.2.0","url":"https://a.test/x"}"#,
        r#"{"version":"nope","url":"https://a.test/x","signature":"s"}"#,
        r#"{"version":"9.2.0","platforms":{"linux-x86_64":{"url":"not a url","signature":"s"}}}"#,
        r#"{"version":"9.2.0","platforms":{"linux-x86_64":{"url":"https://a.test/x"}}}"#,
        "<html>",
    ];
    for json in cases {
        assert!(Manifest::parse(json.as_bytes()).is_err(), "{json}");
    }
}

#[test]
fn only_a_strictly_newer_version_is_an_update() {
    let current = parse_version("9.1.0").unwrap();
    assert!(newer(&parse_version("9.1.1").unwrap(), &current));
    assert!(newer(&parse_version("v10.0.0").unwrap(), &current));
    assert!(!newer(&parse_version("9.1.0").unwrap(), &current));
    assert!(!newer(&parse_version("9.0.9").unwrap(), &current));
    assert!(!newer(&parse_version("9.1.0-beta.1").unwrap(), &current));
    assert!(newer(&current, &parse_version("9.1.0-beta.1").unwrap()));
}

#[test]
fn both_manifest_endpoints_in_the_old_order() {
    let config = UpdaterConfig::system(Some("key"));
    let github = format!("{DOWNLOAD}/latest.json");
    assert_eq!(config.manifests.len(), 2);
    assert_eq!(config.manifests[0], github);
    assert!(config.manifests[1].starts_with("https://images.scnative.dev/x-target/"));
    assert_eq!(
        origin_of(&config.manifests[1]).as_deref(),
        Some(github.as_str())
    );
    assert_eq!(config.pubkey.as_deref(), Some("key"));
    assert!(UpdaterConfig::system(Some("  ")).pubkey.is_none());
    assert!(UpdaterConfig::disabled().manifests.is_empty());
}
