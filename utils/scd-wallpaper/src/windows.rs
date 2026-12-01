use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETDESKWALLPAPER, SystemParametersInfoW};

use crate::reader::{DesktopReader, Reading};

const PATH_CHARS: usize = 1024;

pub const FORMATS: &[&str] = &["jpg", "jpeg", "jfif", "png", "gif", "webp", "bmp", "avif"];

struct WindowsReader;

impl DesktopReader for WindowsReader {
    fn current(&self) -> Reading {
        Box::pin(async {
            tokio::task::spawn_blocking(read_current)
                .await
                .ok()
                .flatten()
        })
    }

    fn formats(&self) -> &'static [&'static str] {
        FORMATS
    }
}

pub(crate) fn create() -> Box<dyn DesktopReader> {
    Box::new(WindowsReader)
}

fn read_current() -> Option<PathBuf> {
    let mut wide = [0u16; PATH_CHARS];
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            PATH_CHARS as u32,
            wide.as_mut_ptr().cast(),
            0,
        )
    };
    let len = wide
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(PATH_CHARS);
    if read == 0 || len == 0 {
        return None;
    }
    let path = PathBuf::from(OsString::from_wide(&wide[..len]));
    let shown = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| FORMATS.contains(&ext.to_ascii_lowercase().as_str()));
    if shown && path.is_file() {
        return Some(path);
    }
    let transcoded = dirs::config_dir()?.join(r"Microsoft\Windows\Themes\TranscodedWallpaper");
    transcoded.is_file().then_some(transcoded)
}
