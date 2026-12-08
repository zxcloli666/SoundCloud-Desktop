use std::path::{Path, PathBuf};

use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

use crate::webview2::WEBVIEW2_APP_GUID;
use crate::{
    APP_REG_KEY, BUNDLE_ID, MAIN_BINARY, MANU_REG_KEY, MANUFACTURER, PRODUCT_NAME, PROTOCOL_KEY,
    UNINST_KEY, UNINSTALLER_BINARY,
};

pub fn read_installed_dir() -> Option<PathBuf> {
    if let Ok(key) = CURRENT_USER.open(APP_REG_KEY)
        && let Ok(val) = key.get_string("")
    {
        let p = crate::win::normalize_path(Path::new(&val));
        if !p.as_os_str().is_empty() {
            return Some(p);
        }
    }
    if let Ok(key) = CURRENT_USER.open(UNINST_KEY)
        && let Ok(val) = key.get_string("InstallLocation")
    {
        let p = crate::win::normalize_path(Path::new(&val));
        if !p.as_os_str().is_empty() {
            return Some(p);
        }
    }
    None
}

pub fn read_old_main_binary() -> Option<String> {
    CURRENT_USER
        .open(UNINST_KEY)
        .and_then(|k| k.get_string("MainBinaryName"))
        .ok()
        .filter(|s| !s.is_empty())
}

pub fn write_app_reg_key(install_dir: &Path) -> Result<(), String> {
    let key = CURRENT_USER
        .create(APP_REG_KEY)
        .map_err(|e| e.to_string())?;
    key.set_string("", install_dir.to_string_lossy().as_ref())
        .map_err(|e| e.to_string())
}

pub fn write_uninstall_key(
    install_dir: &Path,
    version: &str,
    estimated_size_kb: u32,
) -> Result<(), String> {
    let exe = install_dir.join(MAIN_BINARY);
    let uninst = install_dir.join(UNINSTALLER_BINARY);
    let key = CURRENT_USER.create(UNINST_KEY).map_err(|e| e.to_string())?;
    key.set_string("MainBinaryName", MAIN_BINARY)
        .map_err(|e| e.to_string())?;
    key.set_string("DisplayName", PRODUCT_NAME)
        .map_err(|e| e.to_string())?;
    key.set_string("DisplayIcon", format!("\"{}\"", exe.display()))
        .map_err(|e| e.to_string())?;
    key.set_string("DisplayVersion", version)
        .map_err(|e| e.to_string())?;
    key.set_string("Publisher", MANUFACTURER)
        .map_err(|e| e.to_string())?;
    key.set_string("InstallLocation", format!("\"{}\"", install_dir.display()))
        .map_err(|e| e.to_string())?;
    key.set_string("UninstallString", format!("\"{}\"", uninst.display()))
        .map_err(|e| e.to_string())?;
    key.set_u32("NoModify", 1).map_err(|e| e.to_string())?;
    key.set_u32("NoRepair", 1).map_err(|e| e.to_string())?;
    key.set_u32("EstimatedSize", estimated_size_kb)
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn write_protocol_keys(exe_path: &Path) -> Result<(), String> {
    let root = CURRENT_USER
        .create(PROTOCOL_KEY)
        .map_err(|e| e.to_string())?;
    root.set_string("URL Protocol", "")
        .map_err(|e| e.to_string())?;
    root.set_string("", format!("URL:{BUNDLE_ID} protocol"))
        .map_err(|e| e.to_string())?;

    let icon = CURRENT_USER
        .create(format!(r"{PROTOCOL_KEY}\DefaultIcon"))
        .map_err(|e| e.to_string())?;
    icon.set_string("", format!("\"{}\",0", exe_path.display()))
        .map_err(|e| e.to_string())?;

    let cmd = CURRENT_USER
        .create(format!(r"{PROTOCOL_KEY}\shell\open\command"))
        .map_err(|e| e.to_string())?;
    cmd.set_string("", format!("\"{}\" \"%1\"", exe_path.display()))
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_protocol_if_matches(exe_path: &Path) -> Result<(), String> {
    let expected = format!("\"{}\" \"%1\"", exe_path.display()).to_lowercase();
    let current = CURRENT_USER
        .open(format!(r"{PROTOCOL_KEY}\shell\open\command"))
        .and_then(|k| k.get_string(""))
        .ok()
        .map(|s| s.to_lowercase());
    if current.as_deref() == Some(expected.as_str()) {
        let _ = CURRENT_USER.remove_tree(PROTOCOL_KEY);
    }
    Ok(())
}

pub fn set_autostart_enabled(exe_path: &Path, enabled: bool) -> Result<(), String> {
    scd_autostart::set_windows_run_entry(exe_path, enabled)
}

pub fn delete_autostart_entries() {
    let _ = scd_autostart::remove_windows_run_entry();
}

pub fn delete_uninstall_key() {
    let _ = CURRENT_USER.remove_tree(UNINST_KEY);
}

pub fn delete_app_reg_keys() {
    let _ = CURRENT_USER.remove_tree(APP_REG_KEY);
    if let Ok(manu) = CURRENT_USER.open(MANU_REG_KEY) {
        let has_keys = manu.keys().map(|mut k| k.next().is_some()).unwrap_or(false);
        let has_vals = manu
            .values()
            .map(|mut v| v.next().is_some())
            .unwrap_or(false);
        if !has_keys && !has_vals {
            let _ = CURRENT_USER.remove_tree(MANU_REG_KEY);
        }
    }
}

pub fn detect_webview2_version() -> Option<String> {
    let wow64 = format!(r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{WEBVIEW2_APP_GUID}");
    let native = format!(r"SOFTWARE\Microsoft\EdgeUpdate\Clients\{WEBVIEW2_APP_GUID}");
    let user = format!(r"Software\Microsoft\EdgeUpdate\Clients\{WEBVIEW2_APP_GUID}");

    for (root, subkey) in [
        (&LOCAL_MACHINE, wow64.as_str()),
        (&LOCAL_MACHINE, native.as_str()),
        (&CURRENT_USER, user.as_str()),
    ] {
        if let Ok(key) = root.open(subkey)
            && let Ok(ver) = key.get_string("pv")
        {
            let trimmed = ver.trim();
            if !trimmed.is_empty() && trimmed != "0.0.0.0" && trimmed != "0.0.0" {
                return Some(trimmed.to_owned());
            }
        }
    }
    None
}
