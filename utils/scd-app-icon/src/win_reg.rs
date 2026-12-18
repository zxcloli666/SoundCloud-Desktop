use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_SZ, RegCloseKey, RegOpenKeyExW, RegSetValueExW,
};
use windows::core::{HSTRING, PCWSTR};

const UNINST_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\soundcloud-desktop";
const PROTOCOL_ICON_KEY: &str = r"Software\Classes\sc\DefaultIcon";

pub(crate) fn update_registry_icons(exe: &Path, icon: Option<&Path>) {
    let target = icon.unwrap_or(exe);
    let display_icon = format!("\"{}\",0", target.display());
    set_if_key_exists(UNINST_KEY, "DisplayIcon", &display_icon);
    set_if_key_exists(PROTOCOL_ICON_KEY, "", &display_icon);
}

fn set_if_key_exists(subkey: &str, value_name: &str, value: &str) {
    let mut hkey = HKEY::default();
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            &HSTRING::from(subkey),
            Some(0),
            KEY_SET_VALUE,
            &mut hkey,
        )
    };
    if opened != ERROR_SUCCESS {
        return;
    }
    let wide: Vec<u16> = std::ffi::OsStr::new(value)
        .encode_wide()
        .chain([0])
        .collect();
    let bytes = unsafe {
        std::slice::from_raw_parts(wide.as_ptr().cast::<u8>(), wide.len() * size_of::<u16>())
    };
    let name_h = HSTRING::from(value_name);
    let name_ptr = if value_name.is_empty() {
        PCWSTR::null()
    } else {
        PCWSTR(name_h.as_ptr())
    };
    let _ = unsafe { RegSetValueExW(hkey, name_ptr, Some(0), REG_SZ, Some(bytes)) };
    unsafe {
        let _ = RegCloseKey(hkey);
    }
}
