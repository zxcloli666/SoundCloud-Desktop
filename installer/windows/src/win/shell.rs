use std::ffi::{OsString, c_void};
use std::mem::ManuallyDrop;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::System::Com::StructuredStorage::{
    PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0, PropVariantClear,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, CoUninitialize, IPersistFile, STGM_READ,
};
use windows::Win32::System::Variant::VT_LPWSTR;
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{
    ApplicationDestinations, DestinationList, FOLDERID_Desktop, FOLDERID_LocalAppData,
    FOLDERID_Programs, FOLDERID_RoamingAppData, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS,
    FileOpenDialog, IApplicationDestinations, ICustomDestinationList, IFileOpenDialog, IShellItem,
    IShellLinkW, IStartMenuPinnedList, KF_FLAG_DEFAULT, SHCNE_ASSOCCHANGED, SHCNE_UPDATEITEM,
    SHCNF_FLUSH, SHCNF_IDLIST, SHCNF_PATHW, SHChangeNotify, SHCreateItemFromParsingName,
    SHGetKnownFolderPath, SHStrDupW, SIGDN_FILESYSPATH, ShellLink, StartMenuPin,
};
use windows::core::{GUID, HSTRING, Interface, PCWSTR};

use crate::{BUNDLE_ID, PRODUCT_NAME};

const PKEY_APP_USER_MODEL_ID: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 5,
};

fn in_com<T>(work: impl FnOnce() -> T) -> T {
    let entered = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
    let res = work();
    if entered {
        unsafe { CoUninitialize() };
    }
    res
}

fn known_folder(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let path = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let text = OsString::from_wide(path.as_wide());
        CoTaskMemFree(Some(path.as_ptr() as *const c_void));
        Some(PathBuf::from(text))
    }
}

pub fn local_app_data_dir() -> PathBuf {
    known_folder(&FOLDERID_LocalAppData)
        .or_else(dirs::data_local_dir)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Public\AppData\Local"))
}

pub fn roaming_app_data_dir() -> PathBuf {
    known_folder(&FOLDERID_RoamingAppData)
        .or_else(dirs::config_dir)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Public\AppData\Roaming"))
}

pub fn start_menu_shortcut_path() -> Option<PathBuf> {
    known_folder(&FOLDERID_Programs).map(|dir| dir.join(format!("{PRODUCT_NAME}.lnk")))
}

pub fn desktop_shortcut_path() -> Option<PathBuf> {
    known_folder(&FOLDERID_Desktop).map(|dir| dir.join(format!("{PRODUCT_NAME}.lnk")))
}

pub fn create_start_menu_shortcut(exe_path: &Path) -> Result<(), String> {
    let Some(link) = start_menu_shortcut_path() else {
        return Err("Start Menu folder unavailable".to_owned());
    };
    create_shortcut(&link, exe_path)
}

pub fn create_desktop_shortcut(exe_path: &Path) -> Result<(), String> {
    let Some(link) = desktop_shortcut_path() else {
        return Err("Desktop folder unavailable".to_owned());
    };
    create_shortcut(&link, exe_path)
}

pub fn update_shortcut_target_if_matches(link: &Path, old_exe: &Path, new_exe: &Path) -> bool {
    in_com(|| {
        if !shortcut_points_to(link, old_exe) {
            return false;
        }
        create_shortcut_inner(link, new_exe).is_ok()
    })
}

pub fn remove_start_menu_shortcut(exe_path: &Path) {
    if let Some(link) = start_menu_shortcut_path() {
        remove_shortcut_if_matches(&link, exe_path);
    }
}

pub fn remove_desktop_shortcut(exe_path: &Path) {
    if let Some(link) = desktop_shortcut_path() {
        remove_shortcut_if_matches(&link, exe_path);
    }
}

pub fn notify_shell_icon_change(paths: &[PathBuf]) {
    for path in paths {
        if !path.exists() {
            continue;
        }
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let raw = PCWSTR(wide.as_ptr());
        unsafe {
            SHChangeNotify(
                SHCNE_UPDATEITEM,
                SHCNF_PATHW | SHCNF_FLUSH,
                Some(raw.as_ptr().cast()),
                None,
            );
        }
    }
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST | SHCNF_FLUSH, None, None);
    }
}

pub fn delete_app_user_model_id() {
    in_com(|| {
        let app_id = HSTRING::from(BUNDLE_ID);
        if let Ok(list) = unsafe {
            CoCreateInstance::<_, ICustomDestinationList>(
                &DestinationList,
                None,
                CLSCTX_INPROC_SERVER,
            )
        } {
            let _ = unsafe { list.DeleteList(&app_id) };
        }
        if let Ok(dest) = unsafe {
            CoCreateInstance::<_, IApplicationDestinations>(
                &ApplicationDestinations,
                None,
                CLSCTX_INPROC_SERVER,
            )
        } && unsafe { dest.SetAppID(&app_id) }.is_ok()
        {
            let _ = unsafe { dest.RemoveAllDestinations() };
        }
    });
}

pub fn pick_folder(initial: &Path) -> Option<PathBuf> {
    in_com(|| {
        let dialog: IFileOpenDialog =
            unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) }.ok()?;
        let opts = unsafe { dialog.GetOptions() }.ok()?;
        let _ = unsafe { dialog.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM) };
        if initial.is_dir()
            && let Ok(folder) = unsafe {
                SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(initial), None)
            }
        {
            let _ = unsafe { dialog.SetFolder(&folder) };
        }
        unsafe { dialog.Show(None) }.ok()?;
        let item = unsafe { dialog.GetResult() }.ok()?;
        let raw = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }.ok()?;
        let text = OsString::from_wide(unsafe { raw.as_wide() });
        unsafe { CoTaskMemFree(Some(raw.as_ptr() as *const c_void)) };
        let picked = PathBuf::from(text);
        if picked
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case(PRODUCT_NAME))
        {
            Some(picked)
        } else {
            Some(picked.join(PRODUCT_NAME))
        }
    })
}

fn create_shortcut(link: &Path, exe_path: &Path) -> Result<(), String> {
    if let Some(parent) = link.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    crate::log_line(format!("[shortcut] {}", link.display()));
    in_com(|| create_shortcut_inner(link, exe_path)).map_err(|e| e.to_string())
}

fn create_shortcut_inner(link: &Path, exe_path: &Path) -> windows::core::Result<()> {
    let shell: IShellLinkW = unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }?;
    unsafe {
        shell.SetPath(&HSTRING::from(exe_path))?;
        if let Some(dir) = exe_path.parent() {
            shell.SetWorkingDirectory(&HSTRING::from(dir))?;
        }
        shell.SetIconLocation(&HSTRING::from(exe_path), 0)?;
    }
    let props: IPropertyStore = shell.cast()?;
    let app_id = unsafe { SHStrDupW(&HSTRING::from(BUNDLE_ID)) }?;
    let mut propvar = PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: ManuallyDrop::new(PROPVARIANT_0_0 {
                vt: VT_LPWSTR,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: PROPVARIANT_0_0_0 { pwszVal: app_id },
            }),
        },
    };
    let stored = unsafe {
        props
            .SetValue(&PKEY_APP_USER_MODEL_ID, &propvar)
            .and_then(|()| props.Commit())
    };
    let _ = unsafe { PropVariantClear(&mut propvar) };
    stored?;
    let file: IPersistFile = shell.cast()?;
    unsafe { file.Save(&HSTRING::from(link), true) }
}

fn remove_shortcut_if_matches(link: &Path, exe_path: &Path) {
    if !link.is_file() {
        return;
    }
    in_com(|| {
        if !shortcut_points_to(link, exe_path) {
            return;
        }
        unpin_shortcut(link);
        let _ = std::fs::remove_file(link);
    });
}

fn shortcut_points_to(link: &Path, exe_path: &Path) -> bool {
    let Ok(shell) =
        (unsafe { CoCreateInstance::<_, IShellLinkW>(&ShellLink, None, CLSCTX_INPROC_SERVER) })
    else {
        return false;
    };
    let Ok(file) = shell.cast::<IPersistFile>() else {
        return false;
    };
    if unsafe { file.Load(&HSTRING::from(link), STGM_READ) }.is_err() {
        return false;
    }
    let mut buf = [0u16; 1024];
    if unsafe { shell.GetPath(&mut buf, std::ptr::null_mut(), 0) }.is_err() {
        return false;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let target = OsString::from_wide(&buf[..end])
        .to_string_lossy()
        .to_lowercase();
    target == exe_path.to_string_lossy().to_lowercase()
}

fn unpin_shortcut(link: &Path) {
    let Ok(pin) = (unsafe {
        CoCreateInstance::<_, IStartMenuPinnedList>(&StartMenuPin, None, CLSCTX_INPROC_SERVER)
    }) else {
        return;
    };
    if let Ok(item) =
        unsafe { SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(link), None) }
    {
        let _ = unsafe { pin.RemoveFromList(&item) };
    }
}
