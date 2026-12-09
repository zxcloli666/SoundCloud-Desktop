#![cfg(target_os = "windows")]

use std::path::Path;
use std::sync::{Arc, Mutex};

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use sc_i18n::Lang;
use scd_tray::{MenuState, TrayAction, TrayConfig, TrayHandle};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Shell::THBN_CLICKED;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, RegisterWindowMessageW, SendMessageW, WINDOW_EX_STYLE,
    WM_COMMAND, WS_OVERLAPPEDWINDOW,
};
use windows::core::w;

#[tokio::test]
#[ignore = "real OS session, CI step Real OS session"]
async fn windows_taskbar_toolbar_attaches_updates_dispatches_clicks_and_removes_subclass() {
    let _com = ComGuard::init();
    let window = TestWindow::create();
    let actions = Arc::new(Mutex::new(Vec::<TrayAction>::new()));
    let (_dir, _app, handle) = boot_tray_for_taskbar(Arc::clone(&actions));
    let _cleanup = TrayCleanup(handle.clone());

    handle.attach_taskbar(window.hwnd.0 as isize);

    let created_msg = unsafe { RegisterWindowMessageW(w!("TaskbarButtonCreated")) };
    unsafe {
        let _ = SendMessageW(window.hwnd, created_msg, Some(WPARAM(0)), Some(LPARAM(0)));
    }

    handle.sync_menu(MenuState {
        lang: Lang::Ru,
        has_track: true,
        playing: true,
        ..MenuState::default()
    });

    for id in [1u32, 2u32, 3u32] {
        let wparam = WPARAM(((THBN_CLICKED << 16) | id) as usize);
        unsafe {
            let _ = SendMessageW(window.hwnd, WM_COMMAND, Some(wparam), Some(LPARAM(0)));
        }
    }
    assert_eq!(
        *actions.lock().unwrap(),
        vec![
            TrayAction::Previous,
            TrayAction::PlayPause,
            TrayAction::Next,
        ]
    );

    handle.shutdown();
    actions.lock().unwrap().clear();
    let wparam = WPARAM(((THBN_CLICKED << 16) | 2) as usize);
    unsafe {
        let _ = SendMessageW(window.hwnd, WM_COMMAND, Some(wparam), Some(LPARAM(0)));
    }
    assert!(actions.lock().unwrap().is_empty());
}

fn boot_tray_for_taskbar(
    actions: Arc<Mutex<Vec<TrayAction>>>,
) -> (tempfile::TempDir, App, TrayHandle) {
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
    let mut tray_config = TrayConfig::disabled();
    tray_config.on_main_thread(|job| job());
    let mut builder = App::builder(config, tokio::runtime::Handle::current(), ports);
    let handle = scd_tray::register(&mut builder, tray_config, move |action| {
        actions.lock().unwrap().push(action);
    });
    (dir, builder.build(), handle)
}

struct ComGuard {
    entered: bool,
}

impl ComGuard {
    fn init() -> Self {
        let entered = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        Self { entered }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.entered {
            unsafe { CoUninitialize() };
        }
    }
}

struct TestWindow {
    hwnd: HWND,
}

impl TestWindow {
    fn create() -> Self {
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("scd-taskbar-test"),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                120,
                120,
                None,
                None,
                None,
                None,
            )
            .expect("CreateWindowExW must succeed")
        };
        Self { hwnd }
    }
}

impl Drop for TestWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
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
