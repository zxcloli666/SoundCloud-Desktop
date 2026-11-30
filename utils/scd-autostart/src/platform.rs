use std::sync::Mutex;

use sc_store::Doc;

use crate::AutostartConfig;
use crate::flag::Flag;

#[cfg(any(target_os = "macos", target_os = "linux", test))]
use std::path::Path;

#[cfg(any(target_os = "macos", target_os = "linux", test))]
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(any(target_os = "macos", target_os = "linux", test))]
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(crate) fn atomic_write(path: &Path, content: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "target path has no parent directory".to_owned())?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("autostart");
    let pid = std::process::id();
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{name}.{pid}.{seq}.tmp"));
    if let Err(err) = std::fs::write(&tmp, content) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err.to_string());
    }
    if let Err(err) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err.to_string());
    }
    Ok(())
}

pub(crate) fn is_enabled(config: &AutostartConfig, flag: &Flag) -> bool {
    let _ = flag;
    #[cfg(target_os = "macos")]
    {
        crate::macos::is_enabled(config)
    }
    #[cfg(target_os = "linux")]
    {
        crate::linux::is_enabled(config, flag)
    }
    #[cfg(target_os = "windows")]
    {
        crate::windows::is_enabled(config)
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = config;
        false
    }
}

pub(crate) async fn set_enabled(
    config: &AutostartConfig,
    doc: &Doc<Flag>,
    write_lock: &Mutex<()>,
    enabled: bool,
    reason: &str,
) -> Result<(), String> {
    let _ = (doc, write_lock);
    #[cfg(target_os = "macos")]
    {
        crate::macos::set_enabled(config, enabled, reason).await
    }
    #[cfg(target_os = "linux")]
    {
        crate::linux::set_enabled(config, doc, write_lock, enabled, reason).await
    }
    #[cfg(target_os = "windows")]
    {
        crate::windows::set_enabled(config, enabled, reason).await
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = (config, enabled, reason);
        Err("autostart is not supported on this platform".to_owned())
    }
}

pub(crate) fn refresh(config: &AutostartConfig) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        crate::macos::refresh(config)
    }
    #[cfg(target_os = "linux")]
    {
        crate::linux::refresh(config)
    }
    #[cfg(target_os = "windows")]
    {
        crate::windows::refresh(config)
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = config;
        Ok(())
    }
}
