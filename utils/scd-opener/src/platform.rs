use std::process::Command;

use crate::{OpenAction, OpenerError, SettingsPage};

pub(crate) fn spawn_detached(mut cmd: Command) -> Result<(), OpenerError> {
    cmd.spawn()
        .map(|_| ())
        .map_err(|err| OpenerError::Launch(err.to_string()))
}

pub(crate) fn settings_result(url: Option<&'static str>) -> Result<&'static str, OpenerError> {
    url.ok_or_else(|| {
        OpenerError::Unsupported("system settings page is not supported on this os".to_owned())
    })
}

pub(crate) fn settings_url(page: SettingsPage) -> Result<&'static str, OpenerError> {
    #[cfg(target_os = "macos")]
    {
        settings_result(Some(crate::macos::settings_url(page)))
    }
    #[cfg(target_os = "windows")]
    {
        settings_result(Some(crate::windows::settings_url(page)))
    }
    #[cfg(target_os = "linux")]
    {
        settings_result(crate::linux::settings_url(page))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = page;
        settings_result(None)
    }
}

pub(crate) fn settings_fallback_url(page: SettingsPage) -> Option<&'static str> {
    #[cfg(target_os = "macos")]
    {
        match page {
            SettingsPage::AudioCapture => Some(crate::macos::audio_capture_fallback_url()),
            SettingsPage::Microphone => None,
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = page;
        None
    }
}

pub(crate) fn run(action: OpenAction) -> Result<(), OpenerError> {
    #[cfg(target_os = "macos")]
    {
        match action {
            OpenAction::OpenUrl(url) => crate::macos::open_url(&url),
            OpenAction::Reveal(path) => crate::macos::reveal(&path),
            OpenAction::OpenDir(path) => crate::macos::open_dir(&path),
        }
    }
    #[cfg(target_os = "linux")]
    {
        match action {
            OpenAction::OpenUrl(url) => crate::linux::open_url(&url),
            OpenAction::Reveal(path) => crate::linux::reveal(&path),
            OpenAction::OpenDir(path) => crate::linux::open_dir(&path),
        }
    }
    #[cfg(target_os = "windows")]
    {
        match action {
            OpenAction::OpenUrl(url) => crate::windows::open_url(&url),
            OpenAction::Reveal(path) => crate::windows::reveal(&path),
            OpenAction::OpenDir(path) => crate::windows::open_dir(&path),
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = action;
        Err(OpenerError::Launch("unsupported platform".to_owned()))
    }
}
