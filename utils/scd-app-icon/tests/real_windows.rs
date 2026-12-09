#![cfg(target_os = "windows")]

use std::sync::Arc;

use image::{Rgba, RgbaImage};
use sc_app_icon::{DEFAULT, Icon};
use scd_app_icon::AppIconConfig;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, ICON_BIG, ICON_SMALL, SendMessageW, WINDOW_EX_STYLE,
    WM_GETICON, WS_OVERLAPPEDWINDOW,
};
use windows::core::w;

#[test]
#[ignore = "real OS session, CI step Real OS session"]
fn windows_app_icon_writes_ico_sets_wm_icon_and_clears_on_default() {
    let dir = tempfile::tempdir().unwrap();
    let window = TestWindow::create();
    let drivers = AppIconConfig::system()
        .with_exe(dir.path().join("nonexistent-soundcloud-test.exe"))
        .build(dir.path().to_path_buf());
    drivers
        .window
        .as_ref()
        .expect("system driver must expose window handle")
        .attach_window(window.hwnd.0 as isize);

    let custom = Arc::new(RgbaImage::from_pixel(64, 64, Rgba([255, 85, 0, 255])));
    drivers
        .driver
        .apply(&Icon::Custom {
            image: Arc::clone(&custom),
        })
        .unwrap();

    let ico_files: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "ico"))
        .collect();
    assert_eq!(ico_files.len(), 1);

    let big = get_icon(window.hwnd, ICON_BIG);
    let small = get_icon(window.hwnd, ICON_SMALL);
    assert_ne!(big, 0, "WM_GETICON ICON_BIG must be non-null");
    assert_ne!(small, 0, "WM_GETICON ICON_SMALL must be non-null");

    drivers
        .driver
        .apply(&Icon::Preset {
            id: DEFAULT,
            image: custom,
        })
        .unwrap();
    assert_eq!(get_icon(window.hwnd, ICON_BIG), 0);
    assert_eq!(get_icon(window.hwnd, ICON_SMALL), 0);
    let remaining_icos = std::fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "ico"))
        .count();
    assert_eq!(remaining_icos, 0);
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
