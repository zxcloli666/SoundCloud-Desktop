use std::ffi::OsStr;
use std::path::PathBuf;

use crate::DialogError;
use crate::parent::{WindowRunner, resolve_parent};
use crate::platform::{build_dialog, start_dialog};
use crate::purpose::DialogSpec;

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) async fn run(
    spec: DialogSpec,
    window: Option<WindowRunner>,
) -> Result<Vec<PathBuf>, DialogError> {
    if !has_session_env(
        std::env::var_os("DISPLAY").as_deref(),
        std::env::var_os("WAYLAND_DISPLAY").as_deref(),
        std::env::var_os("DBUS_SESSION_BUS_ADDRESS").as_deref(),
    ) {
        return Err(DialogError::Unavailable(
            "no graphical display or xdg-desktop-portal session is available".into(),
        ));
    }
    let parent = resolve_parent(window.as_ref()).await;
    let dialog = build_dialog(&spec, parent.as_ref());
    Ok(start_dialog(dialog, spec.mode).await)
}

fn has_session_env(display: Option<&OsStr>, wayland: Option<&OsStr>, dbus: Option<&OsStr>) -> bool {
    [display, wayland, dbus]
        .into_iter()
        .flatten()
        .any(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_linux_session_environment() {
        assert!(!has_session_env(None, None, None));
        assert!(!has_session_env(Some(OsStr::new("")), None, None));
        assert!(has_session_env(Some(OsStr::new(":0")), None, None));
        assert!(has_session_env(None, Some(OsStr::new("wayland-0")), None));
        assert!(has_session_env(
            None,
            None,
            Some(OsStr::new("unix:path=/run/user/1000/bus"))
        ));
    }
}
