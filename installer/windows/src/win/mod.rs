mod reg;
mod shell;
mod verify;

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{ERROR_MORE_DATA, ERROR_SUCCESS};
use windows::Win32::Globalization::GetUserDefaultLocaleName;
use windows::Win32::Storage::FileSystem::{
    MOVEFILE_DELAY_UNTIL_REBOOT, MOVEFILE_REPLACE_EXISTING, MoveFileExW,
};
use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
use windows::Win32::System::RestartManager::{
    CCH_RM_SESSION_KEY, RmEndSession, RmForceShutdown, RmGetList, RmRegisterResources, RmShutdown,
    RmStartSession,
};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

pub use reg::{
    delete_app_reg_keys, delete_autostart_entries, delete_protocol_if_matches,
    delete_uninstall_key, detect_webview2_version, read_installed_dir, read_old_main_binary,
    set_autostart_enabled, write_app_reg_key, write_protocol_keys, write_uninstall_key,
};
pub use shell::{
    create_desktop_shortcut, create_start_menu_shortcut, delete_app_user_model_id,
    desktop_shortcut_path, local_app_data_dir, notify_shell_icon_change, pick_folder,
    remove_desktop_shortcut, remove_start_menu_shortcut, roaming_app_data_dir,
    start_menu_shortcut_path, update_shortcut_target_if_matches,
};
pub use verify::{run_webview2_installer, verify_microsoft_signature};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn enable_dpi_awareness() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

pub fn attach_parent_console() {
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

pub fn system_locale_tag() -> Option<String> {
    let mut buf = [0u16; 85];
    let len = unsafe { GetUserDefaultLocaleName(&mut buf) };
    if len <= 1 {
        return None;
    }
    let end = (len as usize).saturating_sub(1).min(buf.len());
    Some(String::from_utf16_lossy(&buf[..end]))
}

pub fn stop_running_app(exe_path: &Path, wait_grace: Duration) -> Result<(), String> {
    if !exe_path.exists() {
        return Ok(());
    }
    let deadline = Instant::now() + wait_grace;
    loop {
        match count_locking_processes(exe_path) {
            Ok(0) => return Ok(()),
            Ok(_) if Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(200));
            }
            Ok(_) => break,
            Err(_) => return Ok(()),
        }
    }
    shutdown_locking_processes(exe_path)
}

fn count_locking_processes(exe_path: &Path) -> Result<u32, String> {
    let mut handle = 0u32;
    let mut key = [0u16; (CCH_RM_SESSION_KEY as usize) + 1];
    let err = unsafe { RmStartSession(&mut handle, Some(0), PWSTR(key.as_mut_ptr())) };
    if err != ERROR_SUCCESS {
        return Err(format!("RmStartSession failed: {}", err.0));
    }
    let wide = to_wide(exe_path.as_os_str());
    let files = [PCWSTR(wide.as_ptr())];
    let reg = unsafe { RmRegisterResources(handle, Some(&files), None, None) };
    if reg != ERROR_SUCCESS {
        unsafe {
            let _ = RmEndSession(handle);
        }
        return Err(format!("RmRegisterResources failed: {}", reg.0));
    }
    let mut needed = 0u32;
    let mut count = 0u32;
    let mut reasons = 0u32;
    let list = unsafe { RmGetList(handle, &mut needed, &mut count, None, &mut reasons) };
    unsafe {
        let _ = RmEndSession(handle);
    }
    if list == ERROR_MORE_DATA {
        Ok(needed.max(1))
    } else {
        Ok(0)
    }
}

fn shutdown_locking_processes(exe_path: &Path) -> Result<(), String> {
    let mut handle = 0u32;
    let mut key = [0u16; (CCH_RM_SESSION_KEY as usize) + 1];
    let err = unsafe { RmStartSession(&mut handle, Some(0), PWSTR(key.as_mut_ptr())) };
    if err != ERROR_SUCCESS {
        return Err(format!("RmStartSession failed: {}", err.0));
    }
    let wide = to_wide(exe_path.as_os_str());
    let files = [PCWSTR(wide.as_ptr())];
    let reg = unsafe { RmRegisterResources(handle, Some(&files), None, None) };
    if reg != ERROR_SUCCESS {
        unsafe {
            let _ = RmEndSession(handle);
        }
        return Err(format!("RmRegisterResources failed: {}", reg.0));
    }
    let shut = unsafe { RmShutdown(handle, RmForceShutdown.0 as u32, None) };
    unsafe {
        let _ = RmEndSession(handle);
    }
    if shut != ERROR_SUCCESS {
        return Err(format!("RmShutdown failed: {}", shut.0));
    }
    Ok(())
}

pub fn launch_app(exe_path: &Path, args: &[String]) -> Result<(), String> {
    let params = args
        .iter()
        .map(|arg| quote_win_arg(arg))
        .collect::<Vec<_>>()
        .join(" ");
    let file = HSTRING::from(exe_path);
    let params_h = HSTRING::from(params);
    let work_dir = exe_path.parent().map(HSTRING::from);
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &file,
            if params_h.is_empty() {
                PCWSTR::null()
            } else {
                PCWSTR(params_h.as_ptr())
            },
            work_dir
                .as_ref()
                .map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr())),
            SW_SHOW,
        )
    };
    let code = result.0 as isize;
    if code <= 32 {
        return Err(format!("ShellExecuteW launch failed with code {code}"));
    }
    Ok(())
}

pub fn open_url(url: &str) -> Result<(), String> {
    let target = HSTRING::from(url);
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &target,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        )
    };
    let code = result.0 as isize;
    if code <= 32 {
        return Err(format!("ShellExecuteW url failed with code {code}"));
    }
    Ok(())
}

pub fn remove_self_and_dir(uninstaller_path: &Path, install_dir: &Path) {
    let pid = std::process::id();
    let temp_copy = std::env::temp_dir().join(format!("scd-uninst-{pid}.tmp"));
    let src = HSTRING::from(uninstaller_path);
    let dst = HSTRING::from(temp_copy.as_path());
    let moved = unsafe { MoveFileExW(&src, &dst, MOVEFILE_REPLACE_EXISTING) }.is_ok();
    if moved {
        let _ = std::fs::remove_dir(install_dir);
        unsafe {
            let _ = MoveFileExW(&dst, PCWSTR::null(), MOVEFILE_DELAY_UNTIL_REBOOT);
        }
        spawn_delayed_cleanup(&temp_copy, None);
    } else {
        unsafe {
            let _ = MoveFileExW(&src, PCWSTR::null(), MOVEFILE_DELAY_UNTIL_REBOOT);
        }
        spawn_delayed_cleanup(uninstaller_path, Some(install_dir));
    }
}

fn spawn_delayed_cleanup(file: &Path, dir: Option<&Path>) {
    let file_s = file.to_string_lossy().replace('"', "");
    let script = match dir {
        Some(d) => {
            let dir_s = d.to_string_lossy().replace('"', "");
            format!(
                "for /L %i in (1,1,20) do @(del /f /q \"{file_s}\" 2>nul & rmdir \"{dir_s}\" 2>nul & if not exist \"{file_s}\" exit 0 & ping -n 1 -w 250 127.0.0.1 >nul)"
            )
        }
        None => format!(
            "for /L %i in (1,1,20) do @(del /f /q \"{file_s}\" 2>nul & if not exist \"{file_s}\" exit 0 & ping -n 1 -w 250 127.0.0.1 >nul)"
        ),
    };
    let _ = Command::new("cmd.exe")
        .args(["/d", "/c", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

pub fn quote_win_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '"']) {
        return arg.to_owned();
    }
    let mut out = String::from("\"");
    let mut slashes = 0usize;
    for ch in arg.chars() {
        if ch == '\\' {
            slashes += 1;
        } else {
            if ch == '"' {
                out.extend(std::iter::repeat_n('\\', slashes + 1));
            }
            slashes = 0;
        }
        out.push(ch);
    }
    out.extend(std::iter::repeat_n('\\', slashes));
    out.push('"');
    out
}

pub(crate) fn to_wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

pub(crate) fn normalize_path(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    let trimmed = raw.trim().trim_matches('"');
    PathBuf::from(trimmed)
}
