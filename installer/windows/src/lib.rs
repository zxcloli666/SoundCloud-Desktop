pub mod cli;
pub mod i18n;
pub mod icons;
#[cfg(windows)]
pub mod install;
pub mod payload;
mod payload_pack;
pub mod ui;
#[cfg(windows)]
pub mod uninstall;
pub mod webview2;

#[cfg(windows)]
pub mod win;

#[cfg(windows)]
pub use win as sys;

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

pub const PRODUCT_NAME: &str = "soundcloud-desktop";
pub const DISPLAY_TITLE: &str = "SoundCloud";
pub const BUNDLE_ID: &str = "com.soundcloud.desktop";
pub const MANUFACTURER: &str = "soundcloud";
pub const MAIN_BINARY: &str = "soundcloud-desktop.exe";
pub const UNINSTALLER_BINARY: &str = "uninstall.exe";
pub const PROTOCOL_SCHEME: &str = "sc";

pub const UNINST_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\soundcloud-desktop";
pub const APP_REG_KEY: &str = r"Software\soundcloud\soundcloud-desktop";
pub const MANU_REG_KEY: &str = r"Software\soundcloud";
pub const PROTOCOL_KEY: &str = r"Software\Classes\sc";

pub const INSTALLER_VERSION: &str = env!("SCD_INSTALLER_VERSION");
pub const INSTALLER_ARCH: &str = env!("SCD_INSTALLER_ARCH");

static LOG_FILE: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();

pub fn init_log(path: Option<PathBuf>) {
    let dest = path.unwrap_or_else(|| std::env::temp_dir().join("soundcloud-desktop-setup.log"));
    let lock = LOG_FILE.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = lock.lock() {
        *guard = Some(dest);
    }
}

pub fn log_line(msg: impl AsRef<str>) {
    let line = msg.as_ref();
    let lock = LOG_FILE.get_or_init(|| Mutex::new(None));
    let path = lock.lock().ok().and_then(|g| g.clone());
    let Some(path) = path else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(file, "{line}");
    }
}

#[cfg(windows)]
pub fn default_install_dir() -> PathBuf {
    if let Some(existing) = sys::read_installed_dir() {
        return existing;
    }
    sys::local_app_data_dir().join(PRODUCT_NAME)
}

#[cfg(windows)]
pub fn app_data_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let roaming = sys::roaming_app_data_dir().join(BUNDLE_ID);
    let local = sys::local_app_data_dir().join(BUNDLE_ID);
    dirs.push(roaming);
    if !dirs.contains(&local) {
        dirs.push(local);
    }
    dirs
}

pub fn dir_size_bytes(path: &Path) -> u64 {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.is_file() {
        return meta.len();
    }
    if !meta.is_dir() {
        return 0;
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| dir_size_bytes(&entry.path()))
        .sum()
}

pub fn compact_display_path(path: &Path) -> String {
    let text = path.to_string_lossy();
    if let Some(idx) = text.find("AppData\\") {
        return text[idx..].to_owned();
    }
    if let Some(idx) = text.find("AppData/") {
        return text[idx..].replace('/', "\\");
    }
    text.into_owned()
}
