#![cfg(target_os = "windows")]

use std::sync::Arc;

use image::{Rgba, RgbaImage};
use sc_app_icon::{DEFAULT, Icon};
use scd_app_icon::AppIconConfig;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, ICON_BIG, ICON_SMALL, ICON_SMALL2, SendMessageW,
    WINDOW_EX_STYLE, WM_GETICON, WS_OVERLAPPEDWINDOW,
};
use windows::core::w;

#[test]
#[ignore = "real OS session, CI step Real OS session"]
fn windows_app_icon_writes_ico_sets_wm_icon_and_keeps_icon_on_default() {
    let dir = tempfile::tempdir().unwrap();
    let window = TestWindow::create();
    let drivers = AppIconConfig::system()
        .with_exe(dir.path().join("nonexistent-soundcloud-test.exe"))
        .build(dir.path().to_path_buf());
    let win_driver = drivers
        .window
        .as_ref()
        .expect("system driver must expose window handle");
    win_driver.attach_window(window.hwnd.0 as isize);

    let custom = Arc::new(RgbaImage::from_pixel(64, 64, Rgba([255, 85, 0, 255])));
    drivers
        .driver
        .apply(&Icon::Custom {
            image: Arc::clone(&custom),
        })
        .unwrap();

    let ico_files = list_icos(dir.path());
    assert_eq!(ico_files.len(), 1);
    let first_ico = ico_files[0].clone();

    assert_ne!(get_icon(window.hwnd, ICON_BIG), 0);
    assert_ne!(get_icon(window.hwnd, ICON_SMALL), 0);
    assert_ne!(get_icon(window.hwnd, ICON_SMALL2), 0);

    let second = Arc::new(RgbaImage::from_pixel(64, 64, Rgba([0, 180, 255, 255])));
    drivers
        .driver
        .apply(&Icon::Custom { image: second })
        .unwrap();
    let ico_files = list_icos(dir.path());
    assert_eq!(ico_files.len(), 1);
    assert_ne!(ico_files[0], first_ico);

    drivers
        .driver
        .apply(&Icon::Preset {
            id: DEFAULT,
            image: custom,
        })
        .unwrap();
    assert_ne!(
        get_icon(window.hwnd, ICON_BIG),
        0,
        "default preset must keep a real window icon instead of sending NULL"
    );
    assert_ne!(get_icon(window.hwnd, ICON_SMALL), 0);
    assert_ne!(get_icon(window.hwnd, ICON_SMALL2), 0);
    assert_eq!(list_icos(dir.path()).len(), 0);

    win_driver.detach_window(window.hwnd.0 as isize);
}

fn list_icos(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "ico"))
        .collect()
}

fn get_icon(hwnd: HWND, kind: u32) -> isize {
    unsafe {
        SendMessageW(
            hwnd,
            WM_GETICON,
            Some(WPARAM(kind as usize)),
            Some(LPARAM(0)),
        )
        .0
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
                w!("scd-app-icon-test"),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                100,
                100,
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
