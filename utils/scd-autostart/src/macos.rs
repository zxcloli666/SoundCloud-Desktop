use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::platform::atomic_write;
use crate::{AutostartConfig, LOGIN_ARG};

pub(crate) fn agent_path(config: &AutostartConfig) -> Option<PathBuf> {
    let file = format!("{}.plist", config.app_id);
    if let Some(dir) = &config.base_dir {
        return Some(dir.join(file));
    }
    dirs::home_dir().map(|home| home.join("Library").join("LaunchAgents").join(file))
}

fn executable(config: &AutostartConfig) -> Result<PathBuf, String> {
    if let Some(exe) = &config.exe {
        return Ok(exe.clone());
    }
    std::env::current_exe().map_err(|e| e.to_string())
}

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn launch_agent(app_id: &str, exe: &Path) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
        <string>{LOGIN_ARG}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>ProcessType</key>
    <string>Interactive</string>
</dict>
</plist>
"#,
        escape_xml(app_id),
        escape_xml(&exe.to_string_lossy()),
    )
}

fn plist_bool_key(text: &str, key: &str) -> Option<bool> {
    let needle = format!("<key>{key}</key>");
    let rest = text.split_once(&needle)?.1.trim_start();
    if rest.starts_with("<true/>") {
        Some(true)
    } else if rest.starts_with("<false/>") {
        Some(false)
    } else {
        None
    }
}

fn plist_enabled(text: &str) -> bool {
    if !text.contains("<plist") {
        return false;
    }
    if plist_bool_key(text, "Disabled") == Some(true) {
        return false;
    }
    plist_bool_key(text, "RunAtLoad") != Some(false)
}

pub(crate) fn is_enabled(config: &AutostartConfig) -> bool {
    agent_path(config)
        .and_then(|path| std::fs::read_to_string(path).ok())
        .is_some_and(|text| plist_enabled(&text))
}

pub(crate) fn write_entry(config: &AutostartConfig, enabled: bool) -> Result<(), String> {
    let path = agent_path(config).ok_or("home dir is unavailable")?;
    if !enabled {
        return match std::fs::remove_file(&path) {
            Err(err) if err.kind() != ErrorKind::NotFound => Err(err.to_string()),
            _ => Ok(()),
        };
    }
    let exe = executable(config)?;
    let content = launch_agent(&config.app_id, &exe);
    atomic_write(&path, content.as_bytes())
}

#[cfg(target_os = "macos")]
pub(crate) async fn set_enabled(
    config: &AutostartConfig,
    enabled: bool,
    _reason: &str,
) -> Result<(), String> {
    let config = config.clone();
    tokio::task::spawn_blocking(move || write_entry(&config, enabled))
        .await
        .map_err(|e| e.to_string())?
}

pub(crate) fn refresh(config: &AutostartConfig) -> Result<(), String> {
    if !is_enabled(config) {
        return Ok(());
    }
    write_entry(config, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_xml_special_chars() {
        let plist = launch_agent(
            "com.soundcloud.desktop",
            Path::new("/Applications/Sound & 'Cloud' <\"App\">/bin"),
        );
        assert!(plist.contains(
            "<string>/Applications/Sound &amp; &apos;Cloud&apos; &lt;&quot;App&quot;&gt;/bin</string>"
        ));
        assert!(plist.contains(&format!("<string>{LOGIN_ARG}</string>")));
        assert!(plist_enabled(&plist));
    }

    #[test]
    fn disabled_plist_is_not_enabled() {
        let disabled = "<plist><dict><key>Disabled</key>\n<true/></dict></plist>";
        assert!(!plist_enabled(disabled));
        let no_run = "<plist><dict><key>RunAtLoad</key> <false/></dict></plist>";
        assert!(!plist_enabled(no_run));
        assert!(!plist_enabled(""));
    }

    #[test]
    fn round_trip_and_refresh_in_temp_dir() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = AutostartConfig::in_dir(dir.path());
        config.exe = Some(PathBuf::from("/Applications/Old.app/Contents/MacOS/sc"));

        assert!(!is_enabled(&config));
        refresh(&config).unwrap();
        assert!(!is_enabled(&config));

        write_entry(&config, true).unwrap();
        assert!(is_enabled(&config));
        let path = agent_path(&config).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("/Applications/Old.app/Contents/MacOS/sc"));

        config.exe = Some(PathBuf::from("/Applications/New.app/Contents/MacOS/sc"));
        refresh(&config).unwrap();
        let updated = std::fs::read_to_string(&path).unwrap();
        assert!(updated.contains("/Applications/New.app/Contents/MacOS/sc"));

        write_entry(&config, false).unwrap();
        assert!(!is_enabled(&config));
        assert!(!path.exists());
        write_entry(&config, false).unwrap();
    }
}
