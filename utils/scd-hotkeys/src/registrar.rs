use global_hotkey::hotkey::HotKey;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum HotkeyBackend {
    Native,
    Wayland,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum HotkeyStatus {
    Registered,
    Taken,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterError {
    Taken,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyState {
    Pressed,
    Released,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    pub id: u32,
    pub state: KeyState,
}

pub trait Registrar: Send + Sync {
    fn backend(&self) -> HotkeyBackend;
    fn register(&self, hotkey: HotKey) -> Result<(), RegisterError>;
    fn unregister(&self, hotkey: HotKey) -> Result<(), RegisterError>;
}

pub struct UnsupportedRegistrar(pub HotkeyBackend);

impl Registrar for UnsupportedRegistrar {
    fn backend(&self) -> HotkeyBackend {
        self.0
    }

    fn register(&self, _hotkey: HotKey) -> Result<(), RegisterError> {
        Err(RegisterError::Unsupported)
    }

    fn unregister(&self, _hotkey: HotKey) -> Result<(), RegisterError> {
        Ok(())
    }
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
pub(crate) fn map_error(error: &global_hotkey::Error) -> RegisterError {
    match error {
        global_hotkey::Error::AlreadyRegistered(_) => RegisterError::Taken,
        global_hotkey::Error::FailedToRegister(message)
            if message.contains("Unknown scancode")
                || message.contains("Unknown VKCode")
                || message.contains("Unable to find keycode") =>
        {
            RegisterError::Unsupported
        }
        _ => RegisterError::Taken,
    }
}
