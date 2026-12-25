use std::path::Path;
use std::process::{Command, Stdio};

#[cfg(target_os = "windows")]
use crate::platform::spawn_detached;
use crate::{OpenerError, SettingsPage};

pub(crate) fn settings_url(page: SettingsPage) -> &'static str {
    match page {
        SettingsPage::Microphone => "ms-settings:privacy-microphone",
        SettingsPage::AudioCapture => "ms-settings:sound",
    }
}

#[cfg(target_os = "windows")]
const SW_SHOWNORMAL: i32 = 1;

#[cfg(target_os = "windows")]
#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteW(
        hwnd: *mut std::ffi::c_void,
        operation: *const u16,
        file: *const u16,
        parameters: *const u16,
        directory: *const u16,
        show_cmd: i32,
    ) -> *mut std::ffi::c_void;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ShellExecuteCall {
    pub verb: &'static str,
    pub target: String,
}

pub(crate) fn strip_verbatim(path: &Path) -> String {
    let raw = path.to_string_lossy();
    if let Some(unc) = raw.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else if let Some(rest) = raw.strip_prefix(r"\\?\") {
        rest.to_owned()
    } else {
        raw.into_owned()
    }
}

pub(crate) fn open_url_call(url: &str) -> ShellExecuteCall {
    ShellExecuteCall {
        verb: "open",
        target: url.to_owned(),
    }
}

pub(crate) fn open_dir_call(path: &Path) -> ShellExecuteCall {
    ShellExecuteCall {
        verb: "open",
        target: strip_verbatim(path),
    }
}

pub(crate) fn reveal_arg(path: &Path) -> String {
    let clean = strip_verbatim(path);
    format!("/select,\"{clean}\"")
}

pub(crate) fn reveal_command(path: &Path) -> Command {
    let arg = reveal_arg(path);
    let mut cmd = Command::new("explorer.exe");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.raw_arg(arg);
    }
    #[cfg(not(target_os = "windows"))]
    {
        cmd.arg(arg);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd
}

pub(crate) fn wide(text: &str) -> Result<Vec<u16>, OpenerError> {
    if text.contains('\0') {
        return Err(OpenerError::Launch("input contains nul byte".to_owned()));
    }
    Ok(text.encode_utf16().chain(std::iter::once(0)).collect())
}

#[cfg(target_os = "windows")]
fn shell_execute(call: ShellExecuteCall) -> Result<(), OpenerError> {
    let verb = wide(call.verb)?;
    let target = wide(&call.target)?;
    let rc = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if (rc as isize) > 32 {
        Ok(())
    } else {
        Err(OpenerError::Launch(format!(
            "ShellExecuteW failed with code {}",
            rc as isize
        )))
    }
}

#[cfg(target_os = "windows")]
pub(crate) fn open_url(url: &str) -> Result<(), OpenerError> {
    shell_execute(open_url_call(url))
}

#[cfg(target_os = "windows")]
pub(crate) fn open_dir(path: &Path) -> Result<(), OpenerError> {
    shell_execute(open_dir_call(path))
}

#[cfg(target_os = "windows")]
pub(crate) fn reveal(path: &Path) -> Result<(), OpenerError> {
    spawn_detached(reveal_command(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(cmd: &Command) -> Vec<String> {
        cmd.get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn builds_explorer_reveal_and_shell_execute_calls() {
        assert_eq!(
            strip_verbatim(Path::new(r"\\?\C:\Users\me\AppData\file.log")),
            r"C:\Users\me\AppData\file.log"
        );
        assert_eq!(
            strip_verbatim(Path::new(r"\\?\UNC\server\share\file.log")),
            r"\\server\share\file.log"
        );
        assert_eq!(
            strip_verbatim(Path::new(r"C:\Users\me\file.log")),
            r"C:\Users\me\file.log"
        );

        let cmd = reveal_command(Path::new(r"\\?\C:\Users\me\My Logs\a, b.log"));
        assert_eq!(cmd.get_program(), "explorer.exe");
        assert_eq!(args(&cmd), [r#"/select,"C:\Users\me\My Logs\a, b.log""#]);

        assert_eq!(
            open_url_call("https://example.com/a?b=1&c=2"),
            ShellExecuteCall {
                verb: "open",
                target: "https://example.com/a?b=1&c=2".to_owned(),
            }
        );
        let prefs_url = settings_url(SettingsPage::Microphone);
        assert_eq!(prefs_url, "ms-settings:privacy-microphone");
        assert_eq!(
            open_url_call(prefs_url),
            ShellExecuteCall {
                verb: "open",
                target: "ms-settings:privacy-microphone".to_owned(),
            }
        );
        assert_eq!(
            settings_url(SettingsPage::AudioCapture),
            "ms-settings:sound"
        );
        assert_eq!(
            open_dir_call(Path::new(r"\\?\C:\Users\me\AppData\Roaming\app")),
            ShellExecuteCall {
                verb: "open",
                target: r"C:\Users\me\AppData\Roaming\app".to_owned(),
            }
        );

        assert_eq!(wide("ok").unwrap(), vec![b'o' as u16, b'k' as u16, 0]);
        assert!(wide("bad\0text").is_err());
    }
}
