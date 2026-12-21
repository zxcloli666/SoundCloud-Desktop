mod flag;
#[cfg(any(target_os = "linux", test))]
mod linux;
#[cfg(any(target_os = "macos", test))]
mod macos;
mod platform;
#[cfg(target_os = "linux")]
mod portal;
mod rpc;
#[cfg(target_os = "windows")]
mod windows;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{Builder, Slice};
use sc_store::{Doc, Error as StoreError, Store};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::flag::Flag;

pub use crate::rpc::{AutostartSetEnabledArgs, AutostartSetMinimizedArgs};
#[cfg(target_os = "windows")]
pub use crate::windows::{
    remove_run_entry as remove_windows_run_entry, set_run_entry_for_exe as set_windows_run_entry,
};

pub const SLICE_KEY: &str = "autostart.state";
pub const LOGIN_ARG: &str = "--autostart";
pub const USER_RESTART_ENV: &str = "SOUNDCLOUD_DESKTOP_USER_RESTART";
pub const APP_IDENTIFIER: &str = "com.soundcloud.desktop";
pub const ENTRY_NAME: &str = "soundcloud-desktop";
pub const DISPLAY_NAME: &str = "SoundCloud Desktop";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AutostartMode {
    #[default]
    System,
    Denied,
    Failing,
}

#[derive(Debug, Clone)]
pub struct AutostartConfig {
    pub app_id: String,
    pub entry_name: String,
    pub display_name: String,
    pub base_dir: Option<PathBuf>,
    pub exe: Option<PathBuf>,
    pub tray_available: bool,
    pub refresh_on_start: bool,
    pub mode: AutostartMode,
}

impl AutostartConfig {
    pub fn system() -> Self {
        Self {
            app_id: APP_IDENTIFIER.to_owned(),
            entry_name: ENTRY_NAME.to_owned(),
            display_name: DISPLAY_NAME.to_owned(),
            base_dir: None,
            exe: None,
            tray_available: false,
            refresh_on_start: true,
            mode: AutostartMode::System,
        }
    }

    pub fn in_dir(base_dir: impl Into<PathBuf>) -> Self {
        Self {
            base_dir: Some(base_dir.into()),
            refresh_on_start: false,
            ..Self::system()
        }
    }

    pub fn denied() -> Self {
        Self {
            refresh_on_start: false,
            mode: AutostartMode::Denied,
            ..Self::system()
        }
    }

    pub fn failing() -> Self {
        Self {
            refresh_on_start: false,
            mode: AutostartMode::Failing,
            ..Self::system()
        }
    }
}

impl Default for AutostartConfig {
    fn default() -> Self {
        Self::system()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct AutostartState {
    pub enabled: bool,
    #[serde(alias = "startMinimized")]
    pub start_minimized: bool,
    #[serde(alias = "trayAvailable")]
    pub tray_available: bool,
}

pub fn is_login_launch<S: AsRef<str>>(args: &[S]) -> bool {
    args.iter().any(|arg| arg.as_ref() == LOGIN_ARG)
}

pub fn windows_run_command(exe: &std::path::Path) -> String {
    format!("\"{}\" {LOGIN_ARG}", exe.display())
}

#[derive(Clone)]
pub struct AutostartHandle {
    config: Arc<AutostartConfig>,
    doc: Doc<Flag>,
    slice: Slice<AutostartState>,
    tray_available: Arc<AtomicBool>,
    write_lock: Arc<Mutex<()>>,
    op_lock: Arc<tokio::sync::Mutex<()>>,
}

impl AutostartHandle {
    pub fn get(&self) -> AutostartState {
        let flag = self.doc.get();
        let enabled = platform::is_enabled(&self.config, &flag);
        self.publish(enabled, flag.start_minimized)
    }

    pub async fn get_async(&self) -> AutostartState {
        let config = Arc::clone(&self.config);
        let flag = self.doc.get();
        let probe_flag = flag.clone();
        let enabled =
            tokio::task::spawn_blocking(move || platform::is_enabled(&config, &probe_flag))
                .await
                .unwrap_or_else(|error| {
                    tracing::warn!(%error, "autostart status probe failed");
                    self.slice.get().enabled
                });
        self.publish(enabled, self.doc.get().start_minimized)
    }

    pub async fn set_enabled(&self, enabled: bool, reason: &str) -> Result<AutostartState, String> {
        let _guard = self.op_lock.lock().await;
        match self.config.mode {
            AutostartMode::Denied => {
                return Ok(self.publish(false, self.doc.get().start_minimized));
            }
            AutostartMode::Failing => {
                return Err("autostart backend unavailable".to_owned());
            }
            AutostartMode::System => {}
        }
        if let Err(error) =
            platform::set_enabled(&self.config, &self.doc, &self.write_lock, enabled, reason).await
        {
            tracing::warn!(enabled, %error, "failed to update autostart entry");
            return Err(error);
        }
        let state = self.get_async().await;
        tracing::info!(
            requested = enabled,
            enabled = state.enabled,
            "updated autostart state"
        );
        Ok(state)
    }

    pub fn set_minimized(&self, start_minimized: bool) -> AutostartState {
        let _guard = self
            .write_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut flag = self.doc.get();
        if flag.start_minimized != start_minimized {
            flag.start_minimized = start_minimized;
            self.doc.set(flag.clone());
        }
        let enabled = self.slice.get().enabled;
        self.publish(enabled, flag.start_minimized)
    }

    pub fn set_tray_available(&self, available: bool) -> AutostartState {
        self.tray_available.store(available, Ordering::Relaxed);
        let enabled = self.slice.get().enabled;
        let start_minimized = self.doc.get().start_minimized;
        self.publish(enabled, start_minimized)
    }

    pub fn refresh(&self) -> Result<(), String> {
        platform::refresh(&self.config)?;
        let _ = self.get();
        Ok(())
    }

    pub fn starts_hidden(&self) -> bool {
        let args: Vec<String> = std::env::args().collect();
        let user_restart = std::env::var_os(USER_RESTART_ENV).is_some();
        self.starts_hidden_with(&args, user_restart)
    }

    pub fn starts_hidden_with<S: AsRef<str>>(&self, args: &[S], user_restart: bool) -> bool {
        !user_restart
            && is_login_launch(args)
            && self.doc.get().start_minimized
            && self.tray_available.load(Ordering::Relaxed)
    }

    pub fn slice(&self) -> &Slice<AutostartState> {
        &self.slice
    }

    pub async fn flush(&self) -> Result<(), StoreError> {
        self.doc.flush().await
    }

    fn publish(&self, enabled: bool, start_minimized: bool) -> AutostartState {
        let tray_available = self.tray_available.load(Ordering::Relaxed);
        let next = AutostartState {
            enabled,
            start_minimized: start_minimized && tray_available,
            tray_available,
        };
        if self.slice.get() != next {
            self.slice.set(next.clone());
        }
        next
    }
}

pub fn register(
    app: &mut Builder,
    store: &Store,
    config: AutostartConfig,
) -> Result<AutostartHandle, StoreError> {
    let doc = flag::open(store, &app.config().data_dir)?;
    if config.refresh_on_start
        && !cfg!(debug_assertions)
        && let Err(error) = platform::refresh(&config)
    {
        tracing::warn!(%error, "failed to refresh autostart entry");
    }
    let flag = doc.get();
    let tray_available = config.tray_available;
    let initial = AutostartState {
        enabled: matches!(config.mode, AutostartMode::System)
            && platform::is_enabled(&config, &flag),
        start_minimized: flag.start_minimized && tray_available,
        tray_available,
    };
    let slice = app.slice(SLICE_KEY, initial);
    let handle = AutostartHandle {
        config: Arc::new(config),
        doc,
        slice,
        tray_available: Arc::new(AtomicBool::new(tray_available)),
        write_lock: Arc::new(Mutex::new(())),
        op_lock: Arc::new(tokio::sync::Mutex::new(())),
    };
    app.provide(handle.clone());
    rpc::register_methods(app);
    Ok(handle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_launch_requires_autostart_arg() {
        assert!(is_login_launch(&["soundcloud-desktop", LOGIN_ARG]));
        assert!(!is_login_launch(&["soundcloud-desktop"]));
        assert!(!is_login_launch(&["soundcloud-desktop", "--autostart=1"]));
    }

    #[test]
    fn windows_run_command_quotes_exe_with_login_arg() {
        let cmd = windows_run_command(std::path::Path::new(
            r"C:\Users\Alex\AppData\Local\soundcloud-desktop\soundcloud-desktop.exe",
        ));
        assert_eq!(
            cmd,
            format!(
                r#""C:\Users\Alex\AppData\Local\soundcloud-desktop\soundcloud-desktop.exe" {LOGIN_ARG}"#
            )
        );
    }
}
