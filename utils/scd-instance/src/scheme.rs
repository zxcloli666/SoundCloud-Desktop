#[cfg(any(target_os = "linux", target_os = "windows", test))]
use std::path::Path;
#[cfg(any(target_os = "linux", target_os = "windows", test))]
use std::sync::atomic::{AtomicU64, Ordering};

use crate::InstanceConfig;

#[cfg(any(target_os = "linux", target_os = "windows", test))]
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

pub(crate) fn is_valid_scheme(scheme: &str) -> bool {
    let mut bytes = scheme.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    first.is_ascii_alphabetic()
        && bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
}

#[cfg(any(target_os = "linux", target_os = "windows", test))]
pub(crate) fn atomic_write(path: &Path, content: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "target path has no parent directory".to_owned())?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("scheme");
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

pub(crate) fn register(config: &InstanceConfig) -> Result<(), String> {
    if !is_valid_scheme(&config.scheme) {
        return Err(format!("invalid url scheme: {}", config.scheme));
    }
    #[cfg(target_os = "linux")]
    {
        crate::linux::register(config)
    }
    #[cfg(target_os = "windows")]
    {
        crate::windows::register(config)
    }
    #[cfg(target_os = "macos")]
    {
        crate::macos::register(config)
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = config;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_rfc3986_schemes() {
        assert!(is_valid_scheme("sc"));
        assert!(is_valid_scheme("sc-desktop+1.0"));
        assert!(!is_valid_scheme(""));
        assert!(!is_valid_scheme("1sc"));
        assert!(!is_valid_scheme("sc://"));
        assert!(!is_valid_scheme("sc\\evil"));
        assert!(!is_valid_scheme("sc\nfoo"));
    }
}
