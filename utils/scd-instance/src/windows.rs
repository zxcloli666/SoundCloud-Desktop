use std::path::{Path, PathBuf};

#[cfg(target_os = "windows")]
use windows_registry::CURRENT_USER;

use crate::InstanceConfig;
use crate::scheme::{atomic_write, is_valid_scheme};

fn executable(config: &InstanceConfig) -> Result<PathBuf, String> {
    if let Some(exe) = &config.exe {
        return Ok(exe.clone());
    }
    std::env::current_exe().map_err(|e| e.to_string())
}

fn scheme_key(scheme: &str) -> String {
    format!(r"Software\Classes\{}", scheme.to_ascii_lowercase())
}

fn default_icon(exe: &Path) -> String {
    format!("\"{}\",0", exe.display())
}

fn command_line(exe: &Path) -> String {
    format!("\"{}\" \"%1\"", exe.display())
}

fn escape_reg(value: &str) -> String {
    value.replace('\\', r"\\").replace('"', r#"\""#)
}

fn reg_file_content(config: &InstanceConfig, exe: &Path) -> String {
    let root = scheme_key(&config.scheme);
    let label = escape_reg(&format!("URL:{}", config.display_name));
    let icon = escape_reg(&default_icon(exe));
    let cmd = escape_reg(&command_line(exe));
    format!(
        "Windows Registry Editor Version 5.00\r\n\
         \r\n\
         [HKEY_CURRENT_USER\\{root}]\r\n\
         @=\"{label}\"\r\n\
         \"URL Protocol\"=\"\"\r\n\
         \r\n\
         [HKEY_CURRENT_USER\\{root}\\DefaultIcon]\r\n\
         @=\"{icon}\"\r\n\
         \r\n\
         [HKEY_CURRENT_USER\\{root}\\shell\\open\\command]\r\n\
         @=\"{cmd}\"\r\n"
    )
}

pub(crate) fn write_reg_file(config: &InstanceConfig, dir: &Path) -> Result<PathBuf, String> {
    if !is_valid_scheme(&config.scheme) {
        return Err(format!("invalid url scheme: {}", config.scheme));
    }
    let exe = executable(config)?;
    let path = dir.join(format!("{}.reg", config.scheme.to_ascii_lowercase()));
    let content = reg_file_content(config, &exe);
    atomic_write(&path, content.as_bytes())?;
    Ok(path)
}

#[cfg(target_os = "windows")]
pub(crate) fn register(config: &InstanceConfig) -> Result<(), String> {
    if !is_valid_scheme(&config.scheme) {
        return Err(format!("invalid url scheme: {}", config.scheme));
    }
    if let Some(dir) = &config.scheme_dir {
        write_reg_file(config, dir)?;
        return Ok(());
    }
    let exe = executable(config)?;
    let root_path = scheme_key(&config.scheme);
    let root = CURRENT_USER.create(&root_path).map_err(|e| e.to_string())?;
    root.set_string("", format!("URL:{}", config.display_name))
        .map_err(|e| e.to_string())?;
    root.set_string("URL Protocol", "")
        .map_err(|e| e.to_string())?;
    let icon = CURRENT_USER
        .create(format!(r"{root_path}\DefaultIcon"))
        .map_err(|e| e.to_string())?;
    icon.set_string("", default_icon(&exe))
        .map_err(|e| e.to_string())?;
    let cmd = CURRENT_USER
        .create(format!(r"{root_path}\shell\open\command"))
        .map_err(|e| e.to_string())?;
    cmd.set_string("", command_line(&exe))
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_hkcu_classes_command_and_icon() {
        let exe = Path::new(r"C:\Program Files\SoundCloud\soundcloud-desktop.exe");
        assert_eq!(scheme_key("SC"), r"Software\Classes\sc");
        assert_eq!(
            command_line(exe),
            r#""C:\Program Files\SoundCloud\soundcloud-desktop.exe" "%1""#
        );
        assert_eq!(
            default_icon(exe),
            r#""C:\Program Files\SoundCloud\soundcloud-desktop.exe",0"#
        );
    }

    #[test]
    fn writes_reg_file_into_temp_dir() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = InstanceConfig::in_dir(dir.path());
        config.exe = Some(PathBuf::from(
            r"C:\Program Files\SoundCloud\soundcloud-desktop.exe",
        ));

        let path = write_reg_file(&config, dir.path()).unwrap();
        assert_eq!(path, dir.path().join("sc.reg"));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains(r"[HKEY_CURRENT_USER\Software\Classes\sc]"));
        assert!(text.contains("\"URL Protocol\"=\"\""));
        assert!(text.contains(r"[HKEY_CURRENT_USER\Software\Classes\sc\shell\open\command]"));
        assert!(
            text.contains(
                r#"@="\"C:\\Program Files\\SoundCloud\\soundcloud-desktop.exe\" \"%1\"""#
            )
        );
    }
}
