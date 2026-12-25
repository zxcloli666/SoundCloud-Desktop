use std::path::Path;
use std::process::{Command, Stdio};

use crate::SettingsPage;
#[cfg(target_os = "macos")]
use crate::{OpenerError, platform::spawn_detached};

pub(crate) fn settings_url(page: SettingsPage) -> &'static str {
    match page {
        SettingsPage::Microphone => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"
        }
        SettingsPage::AudioCapture => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_AudioCapture"
        }
    }
}

pub(crate) fn audio_capture_fallback_url() -> &'static str {
    "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"
}

pub(crate) fn open_url_command(url: &str) -> Command {
    let mut cmd = Command::new("open");
    cmd.arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd
}

pub(crate) fn reveal_command(path: &Path) -> Command {
    let mut cmd = Command::new("open");
    cmd.arg("-R")
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd
}

pub(crate) fn open_dir_command(path: &Path) -> Command {
    let mut cmd = Command::new("open");
    cmd.arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd
}

#[cfg(target_os = "macos")]
pub(crate) fn open_url(url: &str) -> Result<(), OpenerError> {
    spawn_detached(open_url_command(url))
}

#[cfg(target_os = "macos")]
pub(crate) fn reveal(path: &Path) -> Result<(), OpenerError> {
    spawn_detached(reveal_command(path))
}

#[cfg(target_os = "macos")]
pub(crate) fn open_dir(path: &Path) -> Result<(), OpenerError> {
    spawn_detached(open_dir_command(path))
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
    fn builds_open_commands_without_shell() {
        let url_cmd = open_url_command("https://soundcloud.com/discover?q=a&b=1");
        assert_eq!(url_cmd.get_program(), "open");
        assert_eq!(args(&url_cmd), ["https://soundcloud.com/discover?q=a&b=1"]);

        let prefs_url = settings_url(SettingsPage::Microphone);
        assert_eq!(
            prefs_url,
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"
        );
        let prefs_cmd = open_url_command(prefs_url);
        assert_eq!(prefs_cmd.get_program(), "open");
        assert_eq!(args(&prefs_cmd), [prefs_url]);

        let capture_url = settings_url(SettingsPage::AudioCapture);
        assert_eq!(
            capture_url,
            "x-apple.systempreferences:com.apple.preference.security?Privacy_AudioCapture"
        );
        assert_eq!(
            audio_capture_fallback_url(),
            "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"
        );

        let reveal_cmd = reveal_command(Path::new("/Users/me/Logs/my log.txt"));
        assert_eq!(reveal_cmd.get_program(), "open");
        assert_eq!(args(&reveal_cmd), ["-R", "/Users/me/Logs/my log.txt"]);

        let dir_cmd = open_dir_command(Path::new("/Users/me/Application Support/app"));
        assert_eq!(dir_cmd.get_program(), "open");
        assert_eq!(args(&dir_cmd), ["/Users/me/Application Support/app"]);
    }
}
