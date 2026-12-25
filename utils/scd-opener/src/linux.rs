use std::path::Path;
use std::process::{Command, Stdio};

use url::Url;

#[cfg(target_os = "linux")]
use crate::platform::spawn_detached;
use crate::{OpenerError, SettingsPage};

pub(crate) fn settings_url(page: SettingsPage) -> Option<&'static str> {
    match page {
        SettingsPage::Microphone | SettingsPage::AudioCapture => None,
    }
}

#[cfg(target_os = "linux")]
const FM_DEST: &str = "org.freedesktop.FileManager1";
#[cfg(target_os = "linux")]
const FM_PATH: &str = "/org/freedesktop/FileManager1";
#[cfg(target_os = "linux")]
const FM_IFACE: &str = "org.freedesktop.FileManager1";
#[cfg(target_os = "linux")]
const DBUS_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(3);

pub(crate) fn open_url_command(url: &str) -> Command {
    let mut cmd = Command::new("xdg-open");
    cmd.arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd
}

pub(crate) fn open_dir_command(path: &Path) -> Command {
    let mut cmd = Command::new("xdg-open");
    cmd.arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd
}

pub(crate) fn reveal_fallback_dir(path: &Path) -> &Path {
    if path.is_dir() {
        path
    } else {
        path.parent().unwrap_or(path)
    }
}

pub(crate) fn reveal_fallback_command(path: &Path) -> Command {
    open_dir_command(reveal_fallback_dir(path))
}

pub(crate) fn file_uri(path: &Path) -> Result<String, OpenerError> {
    Url::from_file_path(path).map(String::from).map_err(|()| {
        OpenerError::Launch(format!("cannot convert path to uri: {}", path.display()))
    })
}

#[cfg(target_os = "linux")]
pub(crate) fn open_url(url: &str) -> Result<(), OpenerError> {
    spawn_detached(open_url_command(url))
}

#[cfg(target_os = "linux")]
pub(crate) fn open_dir(path: &Path) -> Result<(), OpenerError> {
    spawn_detached(open_dir_command(path))
}

#[cfg(target_os = "linux")]
pub(crate) fn reveal(path: &Path) -> Result<(), OpenerError> {
    match file_uri(path).and_then(|uri| show_items_dbus(&uri)) {
        Ok(()) => Ok(()),
        Err(error) => {
            tracing::warn!(%error, "FileManager1.ShowItems failed, falling back to xdg-open");
            spawn_detached(reveal_fallback_command(path))
        }
    }
}

#[cfg(target_os = "linux")]
fn show_items_dbus(uri: &str) -> Result<(), OpenerError> {
    let uri = uri.to_owned();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|err| OpenerError::Launch(err.to_string()))?;
        rt.block_on(async move {
            tokio::time::timeout(DBUS_TIMEOUT, call_show_items(&uri))
                .await
                .map_err(|_| OpenerError::Launch("FileManager1 timed out".to_owned()))?
        })
    })
    .join()
    .map_err(|_| OpenerError::Launch("dbus worker thread panicked".to_owned()))?
}

#[cfg(target_os = "linux")]
async fn call_show_items(uri: &str) -> Result<(), OpenerError> {
    let connection = zbus::Connection::session()
        .await
        .map_err(|err| OpenerError::Launch(err.to_string()))?;
    let uris = [uri];
    connection
        .call_method(
            Some(FM_DEST),
            FM_PATH,
            Some(FM_IFACE),
            "ShowItems",
            &(&uris[..], ""),
        )
        .await
        .map_err(|err| OpenerError::Launch(err.to_string()))?;
    Ok(())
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
    fn builds_xdg_open_commands_and_file_uri() {
        let url_cmd = open_url_command("https://example.com/a?b=c&d=e");
        assert_eq!(url_cmd.get_program(), "xdg-open");
        assert_eq!(args(&url_cmd), ["https://example.com/a?b=c&d=e"]);

        let dir_cmd = open_dir_command(Path::new("/home/me/.local/share/app"));
        assert_eq!(dir_cmd.get_program(), "xdg-open");
        assert_eq!(args(&dir_cmd), ["/home/me/.local/share/app"]);

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("my file.log");
        std::fs::write(&file, "log").unwrap();

        let fallback_file = reveal_fallback_command(&file);
        assert_eq!(fallback_file.get_program(), "xdg-open");
        assert_eq!(args(&fallback_file), [dir.path().to_string_lossy()]);

        let fallback_dir = reveal_fallback_command(dir.path());
        assert_eq!(fallback_dir.get_program(), "xdg-open");
        assert_eq!(args(&fallback_dir), [dir.path().to_string_lossy()]);

        let uri = file_uri(Path::new("/home/me/my logs/desktop.log")).unwrap();
        assert_eq!(uri, "file:///home/me/my%20logs/desktop.log");

        let err =
            crate::platform::settings_result(settings_url(SettingsPage::Microphone)).unwrap_err();
        assert_eq!(sc_rpc::RpcError::from(err).code, "unsupported");
        let capture_err =
            crate::platform::settings_result(settings_url(SettingsPage::AudioCapture)).unwrap_err();
        assert_eq!(sc_rpc::RpcError::from(capture_err).code, "unsupported");
    }
}
