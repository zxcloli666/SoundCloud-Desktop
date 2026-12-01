use std::io;
use std::path::{Path, PathBuf};

use crate::install::Step;

const APP: &str = "soundcloud-desktop";
const MSI_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Package {
    Nsis,
    Msi,
}

pub(crate) fn package_of(head: &[u8]) -> Option<Package> {
    if head.starts_with(b"MZ") {
        Some(Package::Nsis)
    } else if head.starts_with(&MSI_MAGIC) {
        Some(Package::Msi)
    } else {
        None
    }
}

pub(crate) fn prepare(
    file: &Path,
    head: &[u8],
    version: &str,
    args: &[String],
    temp: PathBuf,
) -> io::Result<Step> {
    let package = package_of(head).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "the update is not an installer")
    })?;
    let dir = tempfile::Builder::new()
        .prefix(&format!("{APP}-{version}-updater-"))
        .tempdir_in(temp)?;
    let ext = match package {
        Package::Nsis => "exe",
        Package::Msi => "msi",
    };
    let name = format!("{APP}-{version}-installer.{ext}");
    std::fs::copy(file, dir.path().join(&name))?;
    let installer = dir.keep().join(name);
    Ok(match package {
        Package::Nsis => Step::Shell {
            params: nsis_params(args),
            program: installer,
        },
        Package::Msi => Step::Shell {
            program: msiexec(std::env::var("SYSTEMROOT").ok()),
            params: msi_params(&installer, args),
        },
    })
}

pub(crate) fn nsis_params(args: &[String]) -> String {
    let mut params = vec!["/P".to_owned(), "/UPDATE".to_owned(), "/R".to_owned()];
    params.push("/ARGS".to_owned());
    params.extend(args.iter().map(|arg| escape_nsis(arg)));
    params.join(" ")
}

pub(crate) fn msi_params(installer: &Path, args: &[String]) -> String {
    let launch_args: Vec<String> = args.iter().map(|arg| escape_msi(arg)).collect();
    [
        "/i".to_owned(),
        format!("\"{}\"", installer.display()),
        "/passive".to_owned(),
        "/promptrestart".to_owned(),
        "AUTOLAUNCHAPP=True".to_owned(),
        format!("LAUNCHAPPARGS=\"{}\"", launch_args.join(" ")),
    ]
    .join(" ")
}

pub(crate) fn msiexec(system_root: Option<String>) -> PathBuf {
    match system_root {
        Some(root) => PathBuf::from(format!("{root}\\System32\\msiexec.exe")),
        None => PathBuf::from("msiexec.exe"),
    }
}

pub(crate) fn escape_nsis(arg: &str) -> String {
    let quote = arg.is_empty() || arg.contains([' ', '\t', '/']);
    let mut out = String::new();
    if quote {
        out.push('"');
    }
    let mut backslashes = 0usize;
    for c in arg.chars() {
        if c == '\\' {
            backslashes += 1;
        } else {
            if c == '"' {
                out.extend(std::iter::repeat_n('\\', backslashes + 1));
            }
            backslashes = 0;
        }
        out.push(c);
    }
    if quote {
        out.extend(std::iter::repeat_n('\\', backslashes));
        out.push('"');
    }
    out
}

pub(crate) fn escape_msi(arg: &str) -> String {
    if arg.is_empty() {
        return "\"\"\"\"".to_owned();
    }
    if !arg.contains([' ', '\t', '"']) {
        return arg.to_owned();
    }
    let quoted = arg.replace('"', r#""""""#);
    let named = arg
        .starts_with('-')
        .then(|| quoted.split_once('='))
        .flatten()
        .filter(|(name, _)| !name.contains([' ', '\t', '"']));
    match named {
        Some((name, value)) => format!("{name}=\"\"{}\"\"", doubled_tail(value)),
        None => format!("\"\"{}\"\"", doubled_tail(&quoted)),
    }
}

fn doubled_tail(text: &str) -> String {
    let slashes = text.len() - text.trim_end_matches('\\').len();
    format!("{text}{}", "\\".repeat(slashes))
}

pub(crate) fn sweep(temp: &Path) {
    let Ok(entries) = std::fs::read_dir(temp) else {
        return;
    };
    let prefix = format!("{APP}-");
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(&prefix) && name.contains("-updater-") {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

#[cfg(windows)]
pub(crate) fn open(program: &Path, params: &str) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOW;
    use windows_sys::w;

    let wide = |text: &std::ffi::OsStr| -> Vec<u16> { text.encode_wide().chain([0]).collect() };
    let file = wide(program.as_os_str());
    let params = wide(std::ffi::OsStr::new(params));
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            w!("open"),
            file.as_ptr(),
            params.as_ptr(),
            std::ptr::null(),
            SW_SHOW,
        )
    };
    let code = result as isize;
    if code <= 32 {
        return Err(io::Error::other(format!(
            "ShellExecuteW failed with code {code}"
        )));
    }
    Ok(())
}
