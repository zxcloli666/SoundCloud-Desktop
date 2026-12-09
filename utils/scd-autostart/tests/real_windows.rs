#![cfg(target_os = "windows")]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use sc_store::Store;
use scd_autostart::{
    AutostartConfig, AutostartHandle, ENTRY_NAME, LOGIN_ARG, register, remove_windows_run_entry,
    set_windows_run_entry,
};
use windows_registry::{CURRENT_USER, Type};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const LEGACY_VALUE: &str = "SoundCloud Desktop";

#[tokio::test]
#[ignore = "real OS session, CI step Real OS session"]
async fn windows_autostart_round_trips_hkcu_run_cleans_legacy_and_detects_disabled_bit() {
    let _cleanup = AutostartCleanup::capture();
    let dir = tempfile::tempdir().unwrap();
    let exe = PathBuf::from(r"C:\Program Files\SoundCloud\soundcloud-desktop.exe");
    let (_app, handle) = boot_system(dir.path(), exe.clone());

    assert!(!handle.get().enabled);

    let run = CURRENT_USER.create(RUN_KEY).unwrap();
    run.set_string(LEGACY_VALUE, r#""C:\Old\soundcloud.exe" --autostart"#)
        .unwrap();
    assert!(handle.get().enabled);

    let state = handle.set_enabled(true, "enable").await.unwrap();
    assert!(state.enabled);
    let expected_cmd = format!("\"{}\" {LOGIN_ARG}", exe.display());
    assert_eq!(run.get_string(ENTRY_NAME).unwrap(), expected_cmd);
    assert!(run.get_value(LEGACY_VALUE).is_err());

    let approved = CURRENT_USER.create(APPROVED_KEY).unwrap();
    let disabled_bytes = [0x03u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    approved
        .set_bytes(ENTRY_NAME, Type::Bytes, &disabled_bytes)
        .unwrap();
    assert!(!handle.get().enabled);

    let reenabled = handle.set_enabled(true, "re-enable").await.unwrap();
    assert!(reenabled.enabled);
    assert!(approved.get_value(ENTRY_NAME).is_err());

    let disabled = handle.set_enabled(false, "disable").await.unwrap();
    assert!(!disabled.enabled);
    assert!(run.get_value(ENTRY_NAME).is_err());

    set_windows_run_entry(&exe, true).unwrap();
    assert_eq!(run.get_string(ENTRY_NAME).unwrap(), expected_cmd);
    remove_windows_run_entry().unwrap();
    assert!(run.get_value(ENTRY_NAME).is_err());
}

fn boot_system(dir: &Path, exe: PathBuf) -> (App, AutostartHandle) {
    let runtime = tokio::runtime::Handle::current();
    let store =
        Store::new(dir.join("state"), runtime.clone()).with_throttle(Duration::from_millis(20));
    let config = Config {
        version: "0.1.0".into(),
        data_dir: dir.to_path_buf(),
        cache_dir: dir.join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
        picker: Arc::new(NoPicker),
    };
    let mut autostart = AutostartConfig::system();
    autostart.refresh_on_start = false;
    autostart.exe = Some(exe);
    let mut builder = App::builder(config, runtime, ports);
    let handle = register(&mut builder, &store, autostart).unwrap();
    (builder.build(), handle)
}

struct AutostartCleanup;

impl AutostartCleanup {
    fn capture() -> Self {
        clear_entries();
        Self
    }
}

impl Drop for AutostartCleanup {
    fn drop(&mut self) {
        clear_entries();
    }
}

fn clear_entries() {
    if let Ok(run) = CURRENT_USER.options().read().write().open(RUN_KEY) {
        let _ = run.remove_value(ENTRY_NAME);
        let _ = run.remove_value(LEGACY_VALUE);
    }
    if let Ok(approved) = CURRENT_USER.options().read().write().open(APPROVED_KEY) {
        let _ = approved.remove_value(ENTRY_NAME);
        let _ = approved.remove_value(LEGACY_VALUE);
    }
}

struct NoopWindow;

impl Window for NoopWindow {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn close(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
        Ok(())
    }
    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

struct NoopOpener;

impl Opener for NoopOpener {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }
    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
    }
}
