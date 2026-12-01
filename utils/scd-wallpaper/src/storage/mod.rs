mod format;
mod media;

use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::WallpaperError;
use crate::types::WallpaperItem;

pub use crate::storage::format::{
    DESKTOP_PREFIX, MAX_WALLPAPER_BYTES, MEDIA_ROUTE, WALLPAPER_EXTENSIONS, is_desktop_wallpaper,
    is_safe_name, is_supported_file, media_url, shown_ext,
};

use crate::storage::format::{downloaded_extension, local_extension};

pub struct WallpaperStorage {
    dir: PathBuf,
    copy_lock: Mutex<()>,
    seq: AtomicU64,
}

impl WallpaperStorage {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            copy_lock: Mutex::new(()),
            seq: AtomicU64::new(1),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn list(&self) -> Vec<WallpaperItem> {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut names = Vec::new();
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if !is_desktop_wallpaper(&name) && is_supported_file(&name) {
                names.push(name);
            }
        }
        names.sort();
        names
            .into_iter()
            .map(|name| WallpaperItem {
                url: media_url(&name),
                name,
            })
            .collect()
    }

    pub fn exists(&self, name: &str) -> bool {
        is_safe_name(name) && is_supported_file(name) && self.dir.join(name).is_file()
    }

    pub fn copy_local(&self, source: &Path) -> Result<WallpaperItem, WallpaperError> {
        let meta = fs::metadata(source).map_err(|error| WallpaperError::Io(error.to_string()))?;
        if !meta.is_file() {
            return Err(WallpaperError::UnsupportedFormat);
        }
        let len = meta.len();
        if len == 0 {
            return Err(WallpaperError::Empty);
        }
        if len > MAX_WALLPAPER_BYTES as u64 {
            return Err(WallpaperError::TooLarge);
        }
        let ext = local_extension(source)?;
        let name = self.next_name(ext);
        let target = self.dir.join(&name);
        let partial = self.dir.join(format!("{name}.part"));
        let _guard = self
            .copy_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        fs::create_dir_all(&self.dir).map_err(|error| WallpaperError::Io(error.to_string()))?;
        if let Err(error) = fs::copy(source, &partial) {
            let _ = fs::remove_file(&partial);
            return Err(WallpaperError::Io(error.to_string()));
        }
        if let Err(error) = fs::rename(&partial, &target) {
            let _ = fs::remove_file(&partial);
            return Err(WallpaperError::Io(error.to_string()));
        }
        Ok(WallpaperItem {
            url: media_url(&name),
            name,
        })
    }

    pub fn save_downloaded(
        &self,
        bytes: &[u8],
        source_url: &str,
    ) -> Result<WallpaperItem, WallpaperError> {
        if bytes.is_empty() {
            return Err(WallpaperError::Empty);
        }
        if bytes.len() > MAX_WALLPAPER_BYTES {
            return Err(WallpaperError::TooLarge);
        }
        let ext = downloaded_extension(bytes, source_url)?;
        let name = self.next_name(ext);
        let target = self.dir.join(&name);
        let partial = self.dir.join(format!("{name}.part"));
        let _guard = self
            .copy_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        fs::create_dir_all(&self.dir).map_err(|error| WallpaperError::Io(error.to_string()))?;
        if let Err(error) = fs::write(&partial, bytes) {
            let _ = fs::remove_file(&partial);
            return Err(WallpaperError::Io(error.to_string()));
        }
        if let Err(error) = fs::rename(&partial, &target) {
            let _ = fs::remove_file(&partial);
            return Err(WallpaperError::Io(error.to_string()));
        }
        Ok(WallpaperItem {
            url: media_url(&name),
            name,
        })
    }

    pub fn delete(&self, name: &str) -> Result<(), WallpaperError> {
        if !is_safe_name(name) || is_desktop_wallpaper(name) {
            return Err(WallpaperError::InvalidName);
        }
        let path = self.dir.join(name);
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(WallpaperError::Io(error.to_string())),
        }
    }

    pub fn cache_desktop(&self, source: &Path, formats: &[&str]) -> Option<String> {
        let ext = shown_ext(source, formats)?;
        let meta = fs::metadata(source).ok().filter(|meta| meta.is_file())?;
        let mut hasher = DefaultHasher::new();
        source.hash(&mut hasher);
        meta.len().hash(&mut hasher);
        meta.modified().ok().hash(&mut hasher);
        let name = format!("{DESKTOP_PREFIX}{:016x}.{ext}", hasher.finish());
        let target = self.dir.join(&name);

        let _copying = self
            .copy_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if target.exists() {
            return Some(name);
        }
        fs::create_dir_all(&self.dir).ok()?;
        let partial = self.dir.join(format!("{name}.part"));
        if fs::copy(source, &partial).is_err() {
            let _ = fs::remove_file(&partial);
            return None;
        }
        if fs::rename(&partial, &target).is_err() {
            let _ = fs::remove_file(&partial);
            return None;
        }
        for entry in fs::read_dir(&self.dir).ok()?.flatten() {
            let file = entry.file_name();
            let file = file.to_string_lossy();
            if file.starts_with(DESKTOP_PREFIX) && file != name {
                let _ = fs::remove_file(entry.path());
            }
        }
        Some(name)
    }

    fn next_name(&self, ext: &str) -> String {
        let ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let seq = self.seq.fetch_add(1, Ordering::Relaxed);
        format!("wallpaper_{ms}_{seq}.{ext}")
    }
}
