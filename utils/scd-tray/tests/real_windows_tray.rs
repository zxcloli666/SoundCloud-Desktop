#![cfg(target_os = "windows")]

use std::path::Path;
use std::sync::Arc;

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use scd_tray::{TrayBackend, TrayConfig, TrayHandle};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::{NOTIFYICONIDENTIFIER, Shell_NotifyIconGetRect};
use windows::core::GUID;

const TRAY_GUID: u128 = 0x5c0d_7a10_4e1a_4b2d_9f13_61c0_0d5e_0001;

#[tokio::test]
#[ignore = "real OS session, CI step Real OS session"]
async fn windows_tray_registers_shell_notify_icon_updates_and_removes_on_shutdown() {
    let (_dir, _app, handle) = boot_system_tray();
    let _cleanup = TrayCleanup(handle.clone());

    let status = handle.status();
    assert!(status.available, "status={status:?}");
    assert_eq!(status.backend, TrayBackend::Native);

    let rect = handle
        .icon_rect()
        .expect("Shell_NotifyIconGetRect via driver must find the tray icon");
    assert!(rect.width > 0 && rect.height > 0, "rect={rect:?}");

    let direct = query_notify_icon_rect_by_guid();
    assert!(direct.is_ok(), "direct Shell_NotifyIconGetRect: {direct:?}");

    handle.set_unread(true);
    handle.set_tooltip("Track - Artist");
    handle.set_unread(false);

    handle.shutdown();
    assert!(handle.icon_rect().is_none());
    assert!(query_notify_icon_rect_by_guid().is_err());
}

fn query_notify_icon_rect_by_guid() -> windows::core::Result<windows::Win32::Foundation::RECT> {
    let id = NOTIFYICONIDENTIFIER {
        cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
        hWnd: HWND::default(),
        uID: 0,
        guidItem: GUID::from_u128(TRAY_GUID),
    };
    unsafe { Shell_NotifyIconGetRect(&id) }
}

fn boot_system_tray() -> (tempfile::TempDir, App, TrayHandle) {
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
    let handle = scd_tray::register(&mut builder, TrayConfig::system(), |_| {});
    (dir, builder.build(), handle)
}

struct TrayCleanup(TrayHandle);

impl Drop for TrayCleanup {
    fn drop(&mut self) {
        self.0.shutdown();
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
