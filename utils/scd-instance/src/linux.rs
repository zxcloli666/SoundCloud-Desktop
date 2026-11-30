use std::path::{Path, PathBuf};
use std::process::Command;

use crate::InstanceConfig;
use crate::scheme::{atomic_write, is_valid_scheme};

pub(crate) fn desktop_file_name(config: &InstanceConfig) -> String {
    format!("{}-handler.desktop", config.entry_name)
}

pub(crate) fn entry_path(config: &InstanceConfig) -> Option<PathBuf> {
    let file = desktop_file_name(config);
    if let Some(dir) = &config.scheme_dir {
        return Some(dir.join(file));
    }
    dirs::data_dir().map(|dir| dir.join("applications").join(file))
}

fn executable(config: &InstanceConfig) -> Result<PathBuf, String> {
    if let Some(exe) = &config.exe {
        return Ok(exe.clone());
    }
    if let Some(appimage) = std::env::var_os("APPIMAGE")
        && !appimage.is_empty()
    {
        return Ok(PathBuf::from(appimage));
    }
    std::env::current_exe().map_err(|e| e.to_string())
}

fn is_sandboxed() -> bool {
    Path::new("/.flatpak-info").exists() || std::env::var_os("FLATPAK_ID").is_some()
}

fn quote_exec(path: &Path) -> String {
    let escaped = path
        .to_string_lossy()
        .replace('\\', "\\\\\\\\")
        .replace('"', "\\\\\"")
        .replace('`', "\\\\`")
        .replace('$', "\\\\$")
        .replace('%', "%%");
    format!("\"{escaped}\"")
}

fn desktop_entry(config: &InstanceConfig, exe: &Path) -> String {
    let scheme = config.scheme.to_ascii_lowercase();
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name={}\n\
         Exec={} %u\n\
         Icon={}\n\
         Terminal=false\n\
         NoDisplay=true\n\
         MimeType=x-scheme-handler/{scheme};\n",
        config.display_name,
        quote_exec(exe),
        config.entry_name,
    )
}

pub(crate) fn write_entry(config: &InstanceConfig) -> Result<PathBuf, String> {
    if !is_valid_scheme(&config.scheme) {
        return Err(format!("invalid url scheme: {}", config.scheme));
    }
    let path = entry_path(config).ok_or("applications dir is unavailable")?;
    let exe = executable(config)?;
    let content = desktop_entry(config, &exe);
    atomic_write(&path, content.as_bytes())?;
    Ok(path)
}

pub(crate) fn register(config: &InstanceConfig) -> Result<(), String> {
    if config.scheme_dir.is_none() && is_sandboxed() {
        return Ok(());
    }
    let path = write_entry(config)?;
    if config.scheme_dir.is_some() {
        return Ok(());
    }
    let file = desktop_file_name(config);
    let mime = format!("x-scheme-handler/{}", config.scheme.to_ascii_lowercase());
    let status = Command::new("xdg-mime")
        .args(["default", &file, &mime])
        .status()
        .map_err(|e| format!("xdg-mime failed to launch: {e}"))?;
    if !status.success() {
        return Err(format!("xdg-mime exited with status {status}"));
    }
    if let Some(dir) = path.parent()
        && let Err(error) = Command::new("update-desktop-database").arg(dir).status()
    {
        tracing::debug!(%error, "update-desktop-database unavailable");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exec_line_escapes_special_characters() {
        let quoted = quote_exec(Path::new("/home/me/My Apps/$sc \"x\" `y` \\ 100%.AppImage"));
        assert_eq!(
            quoted,
            r#""/home/me/My Apps/\\$sc \\"x\\" \\`y\\` \\\\ 100%%.AppImage""#
        );
    }

    #[test]
    fn desktop_entry_sets_mime_type_and_url_placeholder() {
        let config = InstanceConfig::system();
        let entry = desktop_entry(&config, Path::new("/usr/bin/soundcloud-desktop"));
        assert!(entry.contains("Exec=\"/usr/bin/soundcloud-desktop\" %u\n"));
        assert!(entry.contains("MimeType=x-scheme-handler/sc;\n"));
        assert!(entry.contains("NoDisplay=true\n"));
        assert!(entry.contains("Name=SoundCloud Desktop\n"));
    }

    #[test]
    fn writes_desktop_handler_into_temp_dir() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = InstanceConfig::in_dir(dir.path());
        config.exe = Some(PathBuf::from("/opt/soundcloud/soundcloud-desktop"));

        register(&config).unwrap();
        let path = entry_path(&config).unwrap();
        assert_eq!(path, dir.path().join("soundcloud-desktop-handler.desktop"));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("Exec=\"/opt/soundcloud/soundcloud-desktop\" %u\n"));
        assert!(text.contains("MimeType=x-scheme-handler/sc;\n"));
    }
}
