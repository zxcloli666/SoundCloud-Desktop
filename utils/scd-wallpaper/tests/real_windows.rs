#![cfg(windows)]

mod common;

use std::ffi::OsString;
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use common::{Harness, RED_PNG};
use scd_wallpaper::WallpaperConfig;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SPI_GETDESKWALLPAPER, SPI_SETDESKWALLPAPER, SystemParametersInfoW,
};

#[tokio::test]
#[ignore = "real OS session, CI step Real OS session"]
async fn windows_desktop_wallpaper_reads_spi_getdeskwallpaper_and_caches_it() {
    let dir = tempfile::tempdir().unwrap();
    let wall = dir.path().join("scd-wall.png");
    fs::write(&wall, RED_PNG).unwrap();

    let _restore = WallpaperRestore::set_temp(&wall);

    let harness = Harness::with_dir(dir, WallpaperConfig::system());
    let state = harness.wallpaper.follow_desktop(true).await.unwrap();
    assert!(state.following_desktop);
    assert!(state.desktop_available);
    assert!(!state.desktop_lost);
    let name = state.name.expect("desktop wallpaper name must be set");
    assert!(name.starts_with("desktop_"));

    let cached = harness
        .dir
        .path()
        .join("cache")
        .join("wallpapers")
        .join(&name);
    assert_eq!(fs::read(&cached).unwrap(), RED_PNG);

    let stopped = harness.wallpaper.follow_desktop(false).await.unwrap();
    assert!(!stopped.following_desktop);
}

fn wide(text: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    text.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn get_wallpaper() -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            buf.as_mut_ptr().cast(),
            0,
        )
    };
    if ok == 0 {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    (len > 0).then(|| PathBuf::from(OsString::from_wide(&buf[..len])))
}

fn set_wallpaper(path: &Path) -> bool {
    let encoded = wide(path);
    unsafe { SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, encoded.as_ptr() as *mut _, 0) != 0 }
}

struct WallpaperRestore {
    original: Option<PathBuf>,
}

impl WallpaperRestore {
    fn set_temp(path: &Path) -> Self {
        let original = get_wallpaper();
        assert!(
            set_wallpaper(path),
            "SPI_SETDESKWALLPAPER failed for {}",
            path.display()
        );
        Self { original }
    }
}

impl Drop for WallpaperRestore {
    fn drop(&mut self) {
        if let Some(prev) = &self.original {
            let _ = set_wallpaper(prev);
        } else {
            let empty = [0u16; 1];
            unsafe {
                let _ = SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, empty.as_ptr() as *mut _, 0);
            }
        }
    }
}
