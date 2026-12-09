#![cfg(target_os = "linux")]

use std::path::Path;
use std::sync::Arc;

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use scd_hotkeys::{
    GlobalHotkeys, HotkeyAction, HotkeyBackend, HotkeyStatus, HotkeysConfig, HotkeysHandle,
};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "real OS session, CI step Real OS session"]
async fn linux_hotkeys_driver_registers_on_x11_and_detects_wayland_and_missing_display() {
    let orig_display = std::env::var("DISPLAY").ok();
    let orig_wayland = std::env::var("WAYLAND_DISPLAY").ok();
    let orig_session = std::env::var("XDG_SESSION_TYPE").ok();
    let _restore = EnvRestore {
        display: orig_display.clone(),
        wayland: orig_wayland,
        session: orig_session,
    };

    assert!(
        orig_display
            .as_deref()
            .is_some_and(|v| !v.trim().is_empty()),
        "DISPLAY must be set (run under xvfb-run)"
    );

    unsafe {
        std::env::remove_var("WAYLAND_DISPLAY");
        std::env::set_var("XDG_SESSION_TYPE", "x11");
    }
    let (_dir1, _app1, x11_handle) = boot_system();
    assert_eq!(x11_handle.status().backend, HotkeyBackend::Native);
    let bindings = GlobalHotkeys {
        play_pause: "Control+Alt+Shift+KeyM".to_owned(),
        ..GlobalHotkeys::default()
    };
    x11_handle.apply(true, &bindings);
    assert_eq!(
        x11_handle.status().statuses.get(&HotkeyAction::PlayPause),
        Some(&HotkeyStatus::Registered)
    );
    x11_handle.shutdown();

    unsafe {
        std::env::set_var("WAYLAND_DISPLAY", "wayland-0");
    }
    let (_dir2, _app2, wayland_handle) = boot_system();
    assert_eq!(wayland_handle.status().backend, HotkeyBackend::Wayland);
    wayland_handle.apply(true, &bindings);
    assert_eq!(
        wayland_handle
            .status()
            .statuses
            .get(&HotkeyAction::PlayPause),
        Some(&HotkeyStatus::Unsupported)
    );
    wayland_handle.shutdown();

    unsafe {
        std::env::remove_var("WAYLAND_DISPLAY");
        std::env::remove_var("XDG_SESSION_TYPE");
        std::env::remove_var("DISPLAY");
    }
    let (_dir3, _app3, headless_handle) = boot_system();
    assert_eq!(headless_handle.status().backend, HotkeyBackend::Unavailable);
    headless_handle.shutdown();
}

fn boot_system() -> (tempfile::TempDir, App, HotkeysHandle) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        version: "0.1.0".into(),
        data_dir: dir.path().to_path_buf(),
        cache_dir: dir.path().join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
        picker: Arc::new(NoPicker),
    };
    let mut builder = App::builder(config, tokio::runtime::Handle::current(), ports);
    let handle = scd_hotkeys::register(&mut builder, HotkeysConfig::system(), |_| {});
    (dir, builder.build(), handle)
}

struct EnvRestore {
    display: Option<String>,
    wayland: Option<String>,
    session: Option<String>,
}

impl Drop for EnvRestore {
    fn drop(&mut self) {
        restore_var("DISPLAY", self.display.as_deref());
        restore_var("WAYLAND_DISPLAY", self.wayland.as_deref());
        restore_var("XDG_SESSION_TYPE", self.session.as_deref());
    }
}

fn restore_var(key: &str, value: Option<&str>) {
    unsafe {
        match value {
            Some(v) => std::env::set_var(key, v),
            None => std::env::remove_var(key),
        }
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
