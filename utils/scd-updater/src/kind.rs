use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum InstallKind {
    Nsis,
    Msi,
    Portable,
    MacApp,
    AppImage,
    Deb,
    Rpm,
    Aur,
    Flatpak,
    Source,
}

impl InstallKind {
    pub fn detect() -> Self {
        detect()
    }

    pub fn self_updatable(self) -> bool {
        matches!(self, Self::Nsis | Self::Msi | Self::MacApp | Self::AppImage)
    }

    pub fn installer(self) -> Option<&'static str> {
        match self {
            Self::Nsis => Some("nsis"),
            Self::Msi => Some("msi"),
            Self::MacApp => Some("app"),
            Self::AppImage => Some("appimage"),
            Self::Deb => Some("deb"),
            Self::Rpm => Some("rpm"),
            _ => None,
        }
    }
}

pub fn detect() -> InstallKind {
    match std::env::current_exe() {
        Ok(exe) => detect_for(&exe),
        Err(_) => InstallKind::Source,
    }
}

pub fn install_path(kind: InstallKind, exe: &Path) -> PathBuf {
    match kind {
        InstallKind::MacApp => exe
            .ancestors()
            .find(|dir| dir.extension().is_some_and(|ext| ext == "app"))
            .unwrap_or(exe)
            .to_path_buf(),
        InstallKind::AppImage => std::env::var_os("APPIMAGE")
            .map(PathBuf::from)
            .unwrap_or_else(|| exe.to_path_buf()),
        _ => exe.to_path_buf(),
    }
}

#[cfg(windows)]
fn detect_for(exe: &Path) -> InstallKind {
    let program_files: Vec<String> = ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .collect();
    let has_uninstaller = exe
        .parent()
        .is_some_and(|dir| dir.join("uninstall.exe").is_file());
    classify_windows(exe, has_uninstaller, &program_files)
}

#[cfg(target_os = "macos")]
fn detect_for(exe: &Path) -> InstallKind {
    classify_macos(exe)
}

#[cfg(target_os = "linux")]
fn detect_for(exe: &Path) -> InstallKind {
    let probe = LinuxProbe {
        flatpak: std::env::var_os("FLATPAK_ID").is_some() || Path::new("/.flatpak-info").exists(),
        appimage: std::env::var_os("APPIMAGE").is_some(),
        dpkg_entry: Path::new("/var/lib/dpkg/info/soundcloud-desktop.list").exists(),
        pacman: Path::new("/var/lib/pacman").is_dir(),
        rpm: Path::new("/var/lib/rpm").is_dir(),
    };
    classify_linux(exe, &probe)
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
fn detect_for(_exe: &Path) -> InstallKind {
    InstallKind::Source
}

#[cfg_attr(not(any(windows, test)), allow(dead_code))]
pub(crate) fn classify_windows(
    exe: &Path,
    has_uninstaller: bool,
    program_files: &[String],
) -> InstallKind {
    if has_uninstaller {
        return InstallKind::Nsis;
    }
    let exe = exe.to_string_lossy().to_lowercase();
    let installed = program_files.iter().any(|root| {
        let root = root.trim_end_matches(['\\', '/']).to_lowercase();
        !root.is_empty() && exe.starts_with(&format!("{root}\\"))
    });
    if installed {
        InstallKind::Msi
    } else {
        InstallKind::Portable
    }
}

#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
pub(crate) fn classify_macos(exe: &Path) -> InstallKind {
    let in_bundle = exe
        .ancestors()
        .filter_map(|dir| dir.extension())
        .any(|ext| ext == "app");
    if in_bundle {
        InstallKind::MacApp
    } else {
        InstallKind::Source
    }
}

#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
#[derive(Default)]
pub(crate) struct LinuxProbe {
    pub flatpak: bool,
    pub appimage: bool,
    pub dpkg_entry: bool,
    pub pacman: bool,
    pub rpm: bool,
}

#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
pub(crate) fn classify_linux(exe: &Path, probe: &LinuxProbe) -> InstallKind {
    if probe.flatpak {
        return InstallKind::Flatpak;
    }
    if probe.appimage {
        return InstallKind::AppImage;
    }
    if !exe.starts_with("/usr") && !exe.starts_with("/opt") {
        return InstallKind::Source;
    }
    if probe.dpkg_entry {
        InstallKind::Deb
    } else if probe.pacman {
        InstallKind::Aur
    } else if probe.rpm {
        InstallKind::Rpm
    } else {
        InstallKind::Source
    }
}
