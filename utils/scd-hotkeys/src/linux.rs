#[cfg(target_os = "linux")]
use global_hotkey::GlobalHotKeyManager;
#[cfg(target_os = "linux")]
use global_hotkey::hotkey::HotKey;

#[cfg(target_os = "linux")]
use crate::registrar::{HotkeyBackend, RegisterError, Registrar, UnsupportedRegistrar, map_error};

pub fn runs_on_wayland(wayland_display: Option<&str>, session_type: Option<&str>) -> bool {
    let has_display = wayland_display.is_some_and(|value| !value.trim().is_empty());
    let is_wayland = session_type.is_some_and(|value| value.trim().eq_ignore_ascii_case("wayland"));
    has_display || is_wayland
}

#[cfg(target_os = "linux")]
struct X11Registrar {
    manager: GlobalHotKeyManager,
}

#[cfg(target_os = "linux")]
impl Registrar for X11Registrar {
    fn backend(&self) -> HotkeyBackend {
        HotkeyBackend::Native
    }

    fn register(&self, hotkey: HotKey) -> Result<(), RegisterError> {
        self.manager.register(hotkey).map_err(|error| {
            tracing::warn!(id = hotkey.id(), %error, "x11 hotkey register failed");
            map_error(&error)
        })
    }

    fn unregister(&self, hotkey: HotKey) -> Result<(), RegisterError> {
        self.manager.unregister(hotkey).map_err(|error| {
            tracing::warn!(id = hotkey.id(), %error, "x11 hotkey unregister failed");
            map_error(&error)
        })
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn create() -> Box<dyn Registrar> {
    let wayland_display = std::env::var("WAYLAND_DISPLAY").ok();
    let session_type = std::env::var("XDG_SESSION_TYPE").ok();
    if runs_on_wayland(wayland_display.as_deref(), session_type.as_deref()) {
        tracing::info!("global hotkeys unsupported on wayland");
        return Box::new(UnsupportedRegistrar(HotkeyBackend::Wayland));
    }
    let has_x11 = std::env::var("DISPLAY")
        .ok()
        .is_some_and(|value| !value.trim().is_empty());
    if !has_x11 {
        tracing::warn!("DISPLAY is unset; global hotkeys unavailable");
        return Box::new(UnsupportedRegistrar(HotkeyBackend::Unavailable));
    }
    match GlobalHotKeyManager::new() {
        Ok(manager) => Box::new(X11Registrar { manager }),
        Err(error) => {
            tracing::warn!(%error, "x11 hotkey manager failed to start");
            Box::new(UnsupportedRegistrar(HotkeyBackend::Unavailable))
        }
    }
}
