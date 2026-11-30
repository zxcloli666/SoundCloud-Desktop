use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::platform::atomic_write;
use crate::{AutostartConfig, LOGIN_ARG};

#[cfg(target_os = "linux")]
use std::sync::{Mutex, PoisonError};

#[cfg(target_os = "linux")]
use sc_store::Doc;

#[cfg(target_os = "linux")]
use crate::flag::Flag;

#[cfg(target_os = "linux")]
use crate::portal;

pub(crate) fn entry_path(config: &AutostartConfig) -> Option<PathBuf> {
    let file = format!("{}.desktop", config.entry_name);
    if let Some(dir) = &config.base_dir {
        return Some(dir.join(file));
    }
    dirs::config_dir().map(|dir| dir.join("autostart").join(file))
}

fn executable(config: &AutostartConfig) -> Result<PathBuf, String> {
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

fn desktop_entry(config: &AutostartConfig, exe: &Path) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name={}\n\
         Exec={} {LOGIN_ARG}\n\
         Icon={}\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n",
        config.display_name,
        quote_exec(exe),
        config.entry_name,
    )
}

fn entry_enabled(text: &str) -> bool {
    let mut in_desktop_entry = false;
    let mut has_desktop_entry = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_desktop_entry = line == "[Desktop Entry]";
            has_desktop_entry |= in_desktop_entry;
            continue;
        }
        if !in_desktop_entry {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if key == "Hidden" && value.eq_ignore_ascii_case("true") {
            return false;
        }
        if key == "X-GNOME-Autostart-enabled" && value.eq_ignore_ascii_case("false") {
            return false;
        }
    }
    has_desktop_entry
}

fn entry_exists(config: &AutostartConfig) -> bool {
    entry_path(config)
        .and_then(|path| std::fs::read_to_string(path).ok())
        .is_some_and(|text| entry_enabled(&text))
}

pub(crate) fn write_entry(config: &AutostartConfig, enabled: bool) -> Result<(), String> {
    let path = entry_path(config).ok_or("config dir is unavailable")?;
    if !enabled {
        return match std::fs::remove_file(&path) {
            Err(err) if err.kind() != ErrorKind::NotFound => Err(err.to_string()),
            _ => Ok(()),
        };
    }
    let exe = executable(config)?;
    let content = desktop_entry(config, &exe);
    atomic_write(&path, content.as_bytes())
}

#[cfg(target_os = "linux")]
fn use_portal(config: &AutostartConfig) -> bool {
    config.base_dir.is_none() && portal::is_sandboxed()
}

#[cfg(target_os = "linux")]
pub(crate) fn is_enabled(config: &AutostartConfig, flag: &Flag) -> bool {
    if use_portal(config) {
        return flag.portal_enabled;
    }
    entry_exists(config)
}

#[cfg(target_os = "linux")]
pub(crate) async fn set_enabled(
    config: &AutostartConfig,
    doc: &Doc<Flag>,
    write_lock: &Mutex<()>,
    enabled: bool,
    reason: &str,
) -> Result<(), String> {
    if !use_portal(config) {
        let config = config.clone();
        return tokio::task::spawn_blocking(move || write_entry(&config, enabled))
            .await
            .map_err(|e| e.to_string())?;
    }
    let granted = portal::request_autostart(&config.entry_name, enabled, reason).await?;
    let _guard = write_lock.lock().unwrap_or_else(PoisonError::into_inner);
    let mut flag = doc.get();
    if flag.portal_enabled != granted {
        flag.portal_enabled = granted;
        doc.set(flag);
    }
    Ok(())
}

pub(crate) fn refresh(config: &AutostartConfig) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    if use_portal(config) {
        return Ok(());
    }
    if !entry_exists(config) {
        return Ok(());
    }
    write_entry(config, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exec_line_quotes_paths_with_spaces_and_specials() {
        let quoted = quote_exec(Path::new("/home/me/My Apps/$sc \"x\" `y` \\ 100%.AppImage"));
        assert_eq!(
            quoted,
            r#""/home/me/My Apps/\\$sc \\"x\\" \\`y\\` \\\\ 100%%.AppImage""#
        );
    }

    #[test]
    fn entry_launches_with_the_login_arg() {
        let config = AutostartConfig::system();
        let entry = desktop_entry(&config, Path::new("/usr/bin/soundcloud-desktop"));
        assert!(entry.contains("Exec=\"/usr/bin/soundcloud-desktop\" --autostart\n"));
        assert!(entry.contains("Name=SoundCloud Desktop\n"));
        assert!(entry.contains("Icon=soundcloud-desktop\n"));
        assert!(entry_enabled(&entry));
    }

    #[test]
    fn hidden_or_disabled_entries_count_as_disabled() {
        assert!(!entry_enabled("[Desktop Entry]\nHidden=true\n"));
        assert!(!entry_enabled("[Desktop Entry]\nHidden = True\n"));
        assert!(!entry_enabled(
            "[Desktop Entry]\nX-GNOME-Autostart-enabled=false\n"
        ));
        assert!(!entry_enabled(
            "[Desktop Entry]\nX-GNOME-Autostart-enabled = False\n"
        ));
        assert!(!entry_enabled(""));
        assert!(entry_enabled(
            "[Desktop Entry]\n# Hidden=true\nExec=sc\n[Desktop Action a]\nHidden=true\n"
        ));
    }

    #[test]
    fn round_trip_and_refresh_in_temp_dir() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = AutostartConfig::in_dir(dir.path());
        config.exe = Some(PathBuf::from("/opt/old/soundcloud-desktop"));

        assert!(!entry_exists(&config));
        refresh(&config).unwrap();
        assert!(!entry_exists(&config));

        write_entry(&config, true).unwrap();
        assert!(entry_exists(&config));
        let path = entry_path(&config).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("/opt/old/soundcloud-desktop"));

        config.exe = Some(PathBuf::from("/opt/new/soundcloud-desktop"));
        refresh(&config).unwrap();
        let updated = std::fs::read_to_string(&path).unwrap();
        assert!(updated.contains("/opt/new/soundcloud-desktop"));

        write_entry(&config, false).unwrap();
        assert!(!entry_exists(&config));
        assert!(!path.exists());
        write_entry(&config, false).unwrap();
    }
}
