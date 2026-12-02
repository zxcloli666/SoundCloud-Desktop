use std::fs;
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;

pub const TRASH_MARK: &str = ".trash-";
pub const WIPE_THREAD_NAME: &str = "webview-data-wipe";

pub const WINDOWS_CACHE_NAMES: &[&str] = &["EBWebView"];

pub const MACOS_CACHE_NAMES: &[&str] = &[
    "WebKit",
    "Cache.db",
    "Cache.db-shm",
    "Cache.db-wal",
    "fsCachedData",
];

pub const LINUX_WEBKITGTK_NAMES: &[&str] = &[
    "WebKitCache",
    "CacheStorage",
    "MediaCache",
    "AlternativeServices",
    "databases",
    "localstorage",
    "storage",
    "serviceworkers",
    "isolatedsites",
    "mediakeys",
    "mediakeyshashsalts",
    "deviceidhashsalts",
    "itp",
    "resourcemonitorthrottler",
    "cookies",
    "hsts-storage.sqlite",
    "hsts-storage.sqlite-journal",
    "hsts-storage.sqlite-shm",
    "hsts-storage.sqlite-wal",
];

pub fn windows_targets(app_cache_dir: &Path) -> Vec<PathBuf> {
    WINDOWS_CACHE_NAMES
        .iter()
        .map(|name| app_cache_dir.join(name))
        .collect()
}

pub fn macos_targets(app_cache_dir: &Path, home_dir: Option<&Path>, app_id: &str) -> Vec<PathBuf> {
    let mut targets: Vec<PathBuf> = MACOS_CACHE_NAMES
        .iter()
        .map(|name| app_cache_dir.join(name))
        .collect();
    if let Some(home) = home_dir {
        let library = home.join("Library");
        targets.push(library.join("WebKit").join(app_id));
        targets.push(library.join("HTTPStorages").join(app_id));
    }
    targets
}

pub fn linux_targets(app_local_data_dir: &Path) -> Vec<PathBuf> {
    LINUX_WEBKITGTK_NAMES
        .iter()
        .map(|name| app_local_data_dir.join(name))
        .collect()
}

pub fn targets_for_current_os(
    app_cache_dir: &Path,
    app_local_data_dir: &Path,
    home_dir: Option<&Path>,
    app_id: &str,
) -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        let _ = (app_local_data_dir, home_dir, app_id);
        windows_targets(app_cache_dir)
    }
    #[cfg(target_os = "macos")]
    {
        let _ = app_local_data_dir;
        macos_targets(app_cache_dir, home_dir, app_id)
    }
    #[cfg(target_os = "linux")]
    {
        let _ = (app_cache_dir, home_dir, app_id);
        linux_targets(app_local_data_dir)
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = (app_cache_dir, app_local_data_dir, home_dir, app_id);
        Vec::new()
    }
}

pub fn wipe_before_launch(
    app_cache_dir: &Path,
    app_local_data_dir: &Path,
    home_dir: Option<&Path>,
    app_id: &str,
) -> Option<JoinHandle<()>> {
    let targets = targets_for_current_os(app_cache_dir, app_local_data_dir, home_dir, app_id);
    wipe_targets(&targets)
}

pub fn wipe_targets(targets: &[PathBuf]) -> Option<JoinHandle<()>> {
    let trash: Vec<PathBuf> = targets
        .iter()
        .flat_map(|target| leftovers(target).into_iter().chain(move_aside(target)))
        .collect();
    if trash.is_empty() {
        return None;
    }
    tracing::info!("[WebviewData] wiping {} entries", trash.len());
    std::thread::Builder::new()
        .name(WIPE_THREAD_NAME.to_owned())
        .spawn(move || {
            for path in &trash {
                remove_entry(path);
            }
        })
        .ok()
}

pub fn move_aside(target: &Path) -> Option<PathBuf> {
    let name = target.file_name()?.to_str()?;
    let aside = target.with_file_name(format!("{name}{TRASH_MARK}{}", std::process::id()));
    fs::rename(target, &aside).ok()?;
    Some(aside)
}

pub fn leftovers(target: &Path) -> Vec<PathBuf> {
    let (Some(dir), Some(name)) = (target.parent(), target.file_name().and_then(|n| n.to_str()))
    else {
        return Vec::new();
    };
    let prefix = format!("{name}{TRASH_MARK}");
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_str()
                .is_some_and(|file_name| file_name.starts_with(&prefix))
        })
        .map(|entry| entry.path())
        .collect()
}

fn remove_entry(path: &Path) {
    let is_dir = fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir());
    let result = if is_dir {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    if let Err(error) = result {
        tracing::warn!("[WebviewData] {}: {error}", path.display());
    }
}
