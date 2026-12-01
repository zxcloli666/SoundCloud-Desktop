use crate::flatpak::FlatpakScope;
use crate::kind::InstallKind;
use crate::mirror::mirrored;
use crate::release::GithubAsset;
use crate::status::{ManualUpdate, UpdateAsset, UpdaterInfo};

pub const DOWNLOAD_PAGE_URL: &str = "https://getsoundcloud.app/download";
const FLATPAK_APP_ID: &str = "io.github.zxcloli666.SoundcloudDesktop";
const FLATPAK_FILE: &str = "soundcloud-desktop.flatpak";
const AUR_PACKAGE: &str = "soundcloud-bin";

pub fn build(
    info: &UpdaterInfo,
    assets: &[GithubAsset],
    mirror: &str,
    page: Option<String>,
) -> ManualUpdate {
    let asset = pick(assets, info.kind, &info.os, &info.arch);
    let file = asset.map(|asset| asset.name.as_str());
    ManualUpdate {
        hint: hint(info.kind, &info.os).to_owned(),
        commands: commands(info.kind, info.flatpak_scope, file),
        download: asset.map(|asset| UpdateAsset {
            name: asset.name.clone(),
            size: asset.size,
            url: mirrored(mirror, &asset.browser_download_url),
        }),
        page,
        downloads: DOWNLOAD_PAGE_URL.to_owned(),
    }
}

pub fn hint(kind: InstallKind, os: &str) -> &'static str {
    match (kind, os) {
        (InstallKind::Nsis | InstallKind::Msi, _) => "update.hintInstaller",
        (InstallKind::Source, "windows") => "update.hintInstaller",
        (InstallKind::Portable, _) => "update.hintPortable",
        (InstallKind::MacApp, _) | (InstallKind::Source, "macos") => "update.hintMac",
        (InstallKind::AppImage, _) => "update.hintAppImage",
        (InstallKind::Deb, _) => "update.hintDeb",
        (InstallKind::Rpm, _) => "update.hintRpm",
        (InstallKind::Aur, _) => "update.hintAur",
        (InstallKind::Flatpak, _) => "update.hintFlatpak",
        (InstallKind::Source, _) => "update.hintSource",
    }
}

pub fn pick<'a>(
    assets: &'a [GithubAsset],
    kind: InstallKind,
    os: &str,
    arch: &str,
) -> Option<&'a GithubAsset> {
    assets
        .iter()
        .find(|asset| wants(kind, os, arch, &asset.name.to_ascii_lowercase()))
}

fn wants(kind: InstallKind, os: &str, arch: &str, name: &str) -> bool {
    let arm = arch == "aarch64" || arch == "arm64";
    let dmg = || {
        if arm {
            name.ends_with("_aarch64.dmg") || name.ends_with("_arm64.dmg")
        } else {
            name.ends_with("_x64.dmg")
        }
    };
    let pick = |arm_suffix: &str, x64_suffix: &str| {
        name.ends_with(if arm { arm_suffix } else { x64_suffix })
    };
    match kind {
        InstallKind::Portable => name.ends_with("-portable.exe"),
        InstallKind::Msi => is_msi(name),
        InstallKind::Nsis => name.ends_with("_x64-setup.exe"),
        InstallKind::MacApp => dmg(),
        InstallKind::AppImage => pick("_aarch64.appimage", "_amd64.appimage"),
        InstallKind::Deb => pick("_arm64.deb", "_amd64.deb"),
        InstallKind::Rpm => pick(".aarch64.rpm", ".x86_64.rpm"),
        InstallKind::Flatpak => name.ends_with(".flatpak"),
        InstallKind::Aur => false,
        InstallKind::Source => match os {
            "windows" => name.ends_with("_x64-setup.exe"),
            "macos" => dmg(),
            _ => false,
        },
    }
}

fn is_msi(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".msi") else {
        return false;
    };
    let Some(at) = stem.rfind("_x64_") else {
        return false;
    };
    let tail = &stem[at + "_x64_".len()..];
    !tail.is_empty()
        && tail
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub fn commands(kind: InstallKind, scope: Option<FlatpakScope>, file: Option<&str>) -> Vec<String> {
    match (kind, file) {
        (InstallKind::Aur, _) => vec![format!("yay -Syu {AUR_PACKAGE}")],
        (InstallKind::Flatpak, file) => {
            let scope = match scope {
                Some(FlatpakScope::User) => " --user",
                Some(FlatpakScope::System) => " --system",
                None => "",
            };
            vec![
                format!("flatpak update {FLATPAK_APP_ID}"),
                format!(
                    "flatpak install{scope} --reinstall {}",
                    file.unwrap_or(FLATPAK_FILE)
                ),
            ]
        }
        (InstallKind::Deb, Some(file)) => vec![format!("sudo apt install ./{file}")],
        (InstallKind::Rpm, Some(file)) => vec![format!("sudo dnf install ./{file}")],
        (InstallKind::AppImage, Some(file)) => vec![format!("chmod +x {file}")],
        _ => Vec::new(),
    }
}
