#[cfg(any(target_os = "windows", target_os = "linux", test))]
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
#[cfg(any(target_os = "windows", target_os = "linux", test))]
use std::sync::atomic::{AtomicU64, Ordering};

use image::RgbaImage;
use sc_app_icon::AppIconPersistence;

pub type MainThread = Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;

pub(crate) trait Platform: Send + Sync {
    fn apply(&self, icon: &RgbaImage, is_default: bool) -> Result<(), String>;

    fn persistence(&self) -> AppIconPersistence {
        AppIconPersistence::Persistent
    }

    fn attach_window(&self, _hwnd: isize) {}

    fn detach_window(&self, _hwnd: isize) {}
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
struct Unsupported;

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
impl Platform for Unsupported {
    fn apply(&self, _icon: &RgbaImage, _is_default: bool) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(any(target_os = "windows", target_os = "linux", test))]
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[cfg(any(target_os = "windows", target_os = "linux", test))]
pub(crate) fn atomic_write(path: &Path, content: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "target path has no parent directory".to_owned())?;
    std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("app-icon");
    let pid = std::process::id();
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{name}.{pid}.{seq}.tmp"));
    if let Err(error) = std::fs::write(&tmp, content) {
        let _ = std::fs::remove_file(&tmp);
        return Err(error.to_string());
    }
    if let Err(error) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(error.to_string());
    }
    Ok(())
}

pub(crate) fn create(
    data_dir: PathBuf,
    main_thread: Option<MainThread>,
    xdg_data_dir: Option<PathBuf>,
    exe: Option<PathBuf>,
) -> Box<dyn Platform> {
    #[cfg(target_os = "macos")]
    {
        let _ = (data_dir, xdg_data_dir, exe);
        crate::macos::create(main_thread)
    }
    #[cfg(target_os = "windows")]
    {
        let _ = xdg_data_dir;
        crate::windows::create(data_dir, exe, main_thread)
    }
    #[cfg(target_os = "linux")]
    {
        let _ = (main_thread, exe);
        crate::linux::create(data_dir, xdg_data_dir)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = (data_dir, main_thread, xdg_data_dir, exe);
        Box::new(Unsupported)
    }
}
