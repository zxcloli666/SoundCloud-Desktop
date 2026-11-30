use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::driver::{IconDriver, NoopDriver};

pub type MainThread = Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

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

pub(crate) fn create_driver(
    data_dir: PathBuf,
    main_thread: Option<MainThread>,
    xdg_data_dir: Option<PathBuf>,
    exe: Option<PathBuf>,
) -> Box<dyn IconDriver> {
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
        let _ = (data_dir, main_thread, exe);
        crate::linux::create(xdg_data_dir)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = (data_dir, main_thread, xdg_data_dir, exe);
        Box::new(NoopDriver)
    }
}

pub(crate) fn noop_driver() -> Box<dyn IconDriver> {
    Box::new(NoopDriver)
}
