use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn read(rel: &str) -> String {
    let path = repo_root().join(rel);
    fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()))
}

#[test]
fn windows_manifest_build_script_and_subsystem_match_contract() {
    let manifest = read("shell/native/windows-app-manifest.xml");
    assert!(manifest.contains("Microsoft.Windows.Common-Controls"));
    assert!(manifest.contains("version=\"6.0.0.0\""));
    assert!(manifest.contains("<activeCodePage"));
    assert!(manifest.contains(">UTF-8</activeCodePage>"));
    assert!(manifest.contains("PerMonitorV2"));

    let build = read("shell/native/build.rs");
    assert!(build.contains("/MANIFEST:EMBED"));
    assert!(build.contains("/MANIFESTINPUT:"));

    let bin = read("shell/native/src/bin/soundcloud-desktop.rs");
    assert!(bin.contains("#![cfg_attr(not(debug_assertions), windows_subsystem = \"windows\")]"));
}

#[test]
fn macos_info_plist_entitlements_and_signing_script_match_contract() {
    let plist = read("shell/native/Info.plist");
    assert!(plist.contains("<key>NSMicrophoneUsageDescription</key>"));
    assert!(plist.contains("<key>CFBundleURLTypes</key>"));
    assert!(plist.contains("<key>CFBundleURLName</key>"));
    assert!(plist.contains("<string>com.soundcloud.desktop</string>"));
    assert!(plist.contains("<key>CFBundleURLSchemes</key>"));
    assert!(plist.contains("<string>sc</string>"));

    let entitlements = read("shell/native/entitlements.plist");
    assert!(entitlements.contains("<key>com.apple.security.device.audio-input</key>"));
    assert!(entitlements.contains("<true/>"));

    let signing = read("scripts/ci-macos-signing.sh");
    assert!(signing.contains("security create-keychain"));
    assert!(signing.contains("/usr/bin/codesign"));
    assert!(signing.contains("\"SoundCloud Desktop\""));
    assert!(signing.contains("APPLE_SIGNING_IDENTITY="));
}

#[test]
fn linux_linker_flag_appstream_metainfo_and_aur_script_match_contract() {
    let build = read("shell/native/build.rs");
    assert!(build.contains("-Wl,--exclude-libs,ALL"));

    let metainfo = read("installer/linux/com.soundcloud.desktop.metainfo.xml");
    assert!(metainfo.contains("<id>com.soundcloud.desktop</id>"));
    assert!(metainfo.contains("<binary>soundcloud-desktop</binary>"));
    assert!(metainfo.contains("<mediatype>x-scheme-handler/sc</mediatype>"));

    let aur = read(".github/scripts/aur-publish.sh");
    assert!(aur.contains("soundcloud-bin"));
}

#[test]
fn flatpak_manifest_runtime_finish_args_desktop_entry_and_repo_match_contract() {
    let manifest = read(".github/flatpak/io.github.zxcloli666.SoundcloudDesktop.yml");
    for required in [
        "app-id: io.github.zxcloli666.SoundcloudDesktop",
        "runtime: org.gnome.Platform",
        "runtime-version: \"49\"",
        "org.freedesktop.Sdk.Extension.rust-stable",
        "org.freedesktop.Sdk.Extension.node22",
        "org.freedesktop.Sdk.Extension.llvm20",
        "libayatana-appindicator-gtk3.json",
        "v29.3/protoc-29.3-linux-x86_64.zip",
        "sherpa-onnx-v2.0.1-linux-x64-static-lib.tar.bz2",
        "sherpa-onnx-v2.0.1-linux-aarch64-static-lib.tar.bz2",
        "cargo-sources.json",
        "node-sources.json",
        "/app/share/applications/io.github.zxcloli666.SoundcloudDesktop.desktop",
    ] {
        assert!(manifest.contains(required), "manifest missing: {required}");
    }

    for arg in [
        "--share=ipc",
        "--share=network",
        "--socket=x11",
        "--socket=wayland",
        "--socket=pulseaudio",
        "--device=dri",
        "--talk-name=org.freedesktop.Notifications",
        "--talk-name=org.kde.StatusNotifierWatcher",
        "--own-name=org.mpris.MediaPlayer2.soundcloud_desktop",
        "--talk-name=org.mpris.MediaPlayer2.Player",
        "--filesystem=xdg-run/discord-ipc-0",
        "--filesystem=xdg-run/app/com.discordapp.Discord",
        "--filesystem=/media",
        "--filesystem=/run/media",
        "--filesystem=/mnt",
        "--filesystem=xdg-music",
        "--filesystem=xdg-download",
    ] {
        assert!(
            manifest
                .lines()
                .any(|line| line.trim() == format!("- {arg}")),
            "manifest finish-args missing: {arg}"
        );
    }

    let desktop = read(".github/flatpak/io.github.zxcloli666.SoundcloudDesktop.desktop");
    assert!(desktop.contains("Exec=soundcloud-desktop %u"));
    assert!(desktop.contains("MimeType=x-scheme-handler/sc;"));
    assert!(desktop.contains("Actions=safe-render;"));
    assert!(desktop.contains("[Desktop Action safe-render]"));
    assert!(desktop.contains("Exec=soundcloud-desktop --safe-render"));

    let repo_script = read(".github/scripts/flatpak-repo.sh");
    assert!(repo_script.contains("flatpak build-update-repo"));
    assert!(repo_script.contains("--gpg-sign="));
    assert!(repo_script.contains("flatpak build-bundle"));
    assert!(repo_script.contains("soundcloud-desktop.flatpakrepo"));
    assert!(repo_script.contains("soundcloud-desktop.flatpakref"));

    let pages = read(".github/workflows/flatpak-pages.yml");
    assert!(pages.contains("actions/deploy-pages"));
}

#[cfg(target_os = "linux")]
#[test]
fn flatpak_desktop_entry_passes_desktop_file_validate_when_available() {
    let desktop =
        repo_root().join(".github/flatpak/io.github.zxcloli666.SoundcloudDesktop.desktop");
    let output = match std::process::Command::new("desktop-file-validate")
        .arg(&desktop)
        .output()
    {
        Ok(out) => out,
        Err(err)
            if err.kind() == std::io::ErrorKind::NotFound
                && !(cfg!(target_os = "linux") && std::env::var_os("CI").is_some()) =>
        {
            return;
        }
        Err(err) => panic!("desktop-file-validate failed to launch: {err}"),
    };
    assert!(
        output.status.success(),
        "desktop-file-validate failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
