use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Storage::FileSystem::GetLongPathNameW;
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree, IPersistFile, STGM_READ, STGM_READWRITE,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{
    IShellLinkW, SHCNE_UPDATEITEM, SHCNF_FLUSH, SHCNF_PATHW, SHChangeNotify, ShellLink,
};
use windows::core::{GUID, HSTRING, Interface, PCWSTR};

const PATH_LEN: usize = 1024;
const BUNDLE_ID: &str = "com.soundcloud.desktop";
const PKEY_APP_USER_MODEL_ID: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 5,
};

pub(crate) fn repoint(
    link: &Path,
    exe_norm: &str,
    exe: &Path,
    icon: Option<&Path>,
) -> windows::core::Result<bool> {
    let reader: IShellLinkW = unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }?;
    let read_file: IPersistFile = reader.cast()?;
    let path = HSTRING::from(link);
    if unsafe { read_file.Load(&path, STGM_READ) }.is_err() {
        return Ok(false);
    }
    if !matches_our_app(&reader, exe_norm) {
        return Ok(false);
    }
    let (current_icon, current_index) = icon_of(&reader)?;
    let desired = icon.unwrap_or(exe);
    let desired_norm = normalize_path(desired);
    let current_norm = normalize_path(&current_icon);
    let already_matches = match icon {
        Some(_) => current_norm == desired_norm && current_index == 0,
        None => {
            (current_icon.as_os_str().is_empty() || current_norm == exe_norm) && current_index == 0
        }
    };
    if already_matches {
        return Ok(false);
    }
    drop(read_file);
    drop(reader);

    let writer: IShellLinkW = unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }?;
    let write_file: IPersistFile = writer.cast()?;
    unsafe {
        write_file.Load(&path, STGM_READWRITE)?;
        writer.SetIconLocation(&HSTRING::from(desired), 0)?;
        write_file.Save(&path, true)?;
        notify_item(link);
    }
    Ok(true)
}

fn matches_our_app(shell: &IShellLinkW, exe_norm: &str) -> bool {
    if let Ok(resolved) = target(shell)
        && !resolved.as_os_str().is_empty()
        && normalize_path(&resolved) == exe_norm
    {
        return true;
    }
    shortcut_aumid(shell).is_some_and(|id| id.eq_ignore_ascii_case(BUNDLE_ID))
}

fn shortcut_aumid(shell: &IShellLinkW) -> Option<String> {
    let props: IPropertyStore = shell.cast().ok()?;
    let mut prop = unsafe { props.GetValue(&PKEY_APP_USER_MODEL_ID) }.ok()?;
    let wide = unsafe { PropVariantToStringAlloc(&prop) }.ok();
    let _ = unsafe { PropVariantClear(&mut prop) };
    let pwstr = wide?;
    let value = unsafe { pwstr.to_string() }.ok();
    unsafe { CoTaskMemFree(Some(pwstr.0.cast())) };
    value.filter(|s| !s.is_empty())
}

fn target(shell: &IShellLinkW) -> windows::core::Result<PathBuf> {
    let mut path = [0u16; PATH_LEN];
    unsafe { shell.GetPath(&mut path, std::ptr::null_mut(), 0) }?;
    Ok(until_nul(&path))
}

fn icon_of(shell: &IShellLinkW) -> windows::core::Result<(PathBuf, i32)> {
    let mut path = [0u16; PATH_LEN];
    let mut index = 0;
    unsafe { shell.GetIconLocation(&mut path, &mut index) }?;
    Ok((until_nul(&path), index))
}

fn until_nul(text: &[u16]) -> PathBuf {
    let end = text
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(text.len());
    OsString::from_wide(&text[..end]).into()
}

pub(crate) fn normalize_path(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    let expanded = long_path(stripped).unwrap_or_else(|| stripped.to_owned());
    expanded.replace('/', "\\").to_lowercase()
}

fn long_path(raw: &str) -> Option<String> {
    if raw.is_empty() {
        return None;
    }
    let wide: Vec<u16> = std::ffi::OsStr::new(raw).encode_wide().chain([0]).collect();
    let mut buf = [0u16; PATH_LEN];
    let len = unsafe { GetLongPathNameW(PCWSTR(wide.as_ptr()), Some(&mut buf)) } as usize;
    if len == 0 || len >= buf.len() {
        return None;
    }
    Some(String::from_utf16_lossy(&buf[..len]))
}

unsafe fn notify_item(link: &Path) {
    let path: Vec<u16> = link.as_os_str().encode_wide().chain([0]).collect();
    let path = PCWSTR(path.as_ptr());
    unsafe {
        SHChangeNotify(
            SHCNE_UPDATEITEM,
            SHCNF_PATHW | SHCNF_FLUSH,
            Some(path.as_ptr().cast()),
            None,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shortcuts::{in_com, links};

    fn make(link: &Path, exe: &Path) {
        let shell: IShellLinkW =
            unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }.unwrap();
        unsafe { shell.SetPath(&HSTRING::from(exe)) }.unwrap();
        let file: IPersistFile = shell.cast().unwrap();
        unsafe { file.Save(&HSTRING::from(link), true) }.unwrap();
    }

    fn icon_in(link: &Path) -> PathBuf {
        let shell: IShellLinkW =
            unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }.unwrap();
        let file: IPersistFile = shell.cast().unwrap();
        unsafe { file.Load(&HSTRING::from(link), STGM_READ) }.unwrap();
        icon_of(&shell).unwrap().0
    }

    #[test]
    fn only_our_shortcut_gets_the_icon() {
        let dir = tempfile::tempdir().unwrap();
        let exe = std::env::current_exe().unwrap();
        let exe_norm = normalize_path(&exe);
        let (ours, other) = (dir.path().join("ours.lnk"), dir.path().join("other.lnk"));
        let icon = dir.path().join("app-icon-1.ico");
        in_com(|| {
            make(&ours, &exe);
            make(&other, Path::new(r"C:\Windows\notepad.exe"));
            for link in links(dir.path()) {
                repoint(&link, &exe_norm, &exe, Some(&icon)).unwrap();
            }
            assert_eq!(normalize_path(&icon_in(&ours)), normalize_path(&icon));
            assert_ne!(normalize_path(&icon_in(&other)), normalize_path(&icon));

            repoint(&ours, &exe_norm, &exe, None).unwrap();
            assert_eq!(normalize_path(&icon_in(&ours)), exe_norm);
        });
    }
}
