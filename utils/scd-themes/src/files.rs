use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;

use crate::mini_player::limits::MINI_PLAYER_MAX_BYTES;
use crate::rules::{ASSET_MAX_BYTES, CSS_MAX_BYTES, ThemeScheme, is_sha256};

const EXTENSIONS: [&str; 10] = [
    "css", "json", "webp", "png", "jpg", "jpeg", "avif", "gif", "svg", "woff2",
];
const TMP_MAX_AGE: Duration = Duration::from_secs(60 * 60);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ThemeFiles {
    pub css: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(alias = "miniPlayer")]
    pub mini_player: Option<String>,
    pub assets: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct InstalledVersion {
    pub version: String,
    pub hash: String,
    pub rev: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheme: Option<ThemeScheme>,
    pub files: ThemeFiles,
}

impl InstalledVersion {
    pub fn file_names(&self) -> Vec<String> {
        let extra = usize::from(self.files.mini_player.is_some());
        let mut names = Vec::with_capacity(1 + extra + self.files.assets.len());
        names.push(self.files.css.clone());
        if let Some(mp) = &self.files.mini_player {
            names.push(mp.clone());
        }
        names.extend(self.files.assets.values().cloned());
        names
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileStoreError {
    Check(String),
    Download(String),
    Io(String),
}

impl FileStoreError {
    pub fn is_check(&self) -> bool {
        matches!(self, Self::Check(_))
    }
}

impl fmt::Display for FileStoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Check(message) | Self::Download(message) | Self::Io(message) => {
                f.write_str(message)
            }
        }
    }
}

impl std::error::Error for FileStoreError {}

pub fn files_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("themes").join("files")
}

pub fn is_file_name(name: &str) -> bool {
    name.split_once('.')
        .is_some_and(|(sha, ext)| is_sha256(sha) && EXTENSIONS.contains(&ext))
}

pub fn is_served_name(name: &str) -> bool {
    is_file_name(name) && !name.ends_with(".css") && !name.ends_with(".json")
}

fn is_tmp_name(name: &str) -> bool {
    name.strip_suffix(".tmp")
        .and_then(|rest| rest.rsplit_once('.'))
        .is_some_and(|(file, _)| is_file_name(file))
}

pub struct ThemeFileStore {
    pub(crate) dir: PathBuf,
    tmp_counter: AtomicU64,
    pub(crate) pending: Mutex<HashMap<String, usize>>,
    css_cache: Mutex<HashMap<String, String>>,
}

impl ThemeFileStore {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            dir: files_dir(data_dir),
            tmp_counter: AtomicU64::new(0),
            pending: Mutex::new(HashMap::new()),
            css_cache: Mutex::new(HashMap::new()),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn store_checked(
        &self,
        sha: &str,
        ext: &str,
        body: &[u8],
    ) -> Result<String, FileStoreError> {
        if !is_sha256(sha) || !EXTENSIONS.contains(&ext) {
            return Err(FileStoreError::Check("bad theme file name".to_owned()));
        }
        let cap = match ext {
            "css" => CSS_MAX_BYTES,
            "json" => MINI_PLAYER_MAX_BYTES,
            _ => ASSET_MAX_BYTES,
        };
        if body.len() > cap {
            return Err(FileStoreError::Check("theme file too large".to_owned()));
        }
        let name = format!("{sha}.{ext}");
        let target = self.dir.join(&name);
        if has_len(&target, body.len()) {
            return Ok(name);
        }
        if hex::encode(Sha256::digest(body)) != sha {
            return Err(FileStoreError::Check("theme file hash mismatch".to_owned()));
        }
        std::fs::create_dir_all(&self.dir).map_err(|e| FileStoreError::Io(e.to_string()))?;
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let counter = self.tmp_counter.fetch_add(1, Ordering::Relaxed);
        let tmp = self.dir.join(format!("{name}.{nanos}-{counter}.tmp"));
        std::fs::write(&tmp, body).map_err(|e| FileStoreError::Io(e.to_string()))?;
        if let Err(error) = std::fs::rename(&tmp, &target) {
            let _ = std::fs::remove_file(&tmp);
            if !has_len(&target, body.len()) {
                return Err(FileStoreError::Io(error.to_string()));
            }
        }
        Ok(name)
    }

    pub fn collect_garbage(&self, keep: &[String], now: SystemTime) -> Result<u32, FileStoreError> {
        if let Some(bad) = keep.iter().find(|name| !is_file_name(name)) {
            return Err(FileStoreError::Check(format!("bad theme file name: {bad}")));
        }
        if !self
            .pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_empty()
        {
            return Ok(0);
        }
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return Ok(0);
        };
        let keep_set: HashSet<&str> = keep.iter().map(String::as_str).collect();
        let mut removed = 0u32;
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            let stale = if is_file_name(&name) {
                !keep_set.contains(name.as_str())
            } else {
                is_tmp_name(&name)
                    && std::fs::metadata(&path)
                        .and_then(|meta| meta.modified())
                        .is_ok_and(|modified| {
                            now.duration_since(modified).unwrap_or_default() > TMP_MAX_AGE
                        })
            };
            if stale && std::fs::remove_file(&path).is_ok() {
                self.css_cache
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .remove(&name);
                removed += 1;
            }
        }
        Ok(removed)
    }

    pub fn read_css(&self, name: &str) -> Result<String, FileStoreError> {
        if !is_file_name(name) || !name.ends_with(".css") {
            return Err(FileStoreError::Check("bad theme css name".to_owned()));
        }
        if let Some(cached) = self
            .css_cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(name)
            .cloned()
        {
            return Ok(cached);
        }
        let css = std::fs::read_to_string(self.dir.join(name))
            .map_err(|e| FileStoreError::Io(e.to_string()))?;
        self.css_cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(name.to_owned(), css.clone());
        Ok(css)
    }

    pub fn read_mini_player_json(&self, name: &str) -> Result<Vec<u8>, FileStoreError> {
        if !is_file_name(name) || !name.ends_with(".json") {
            return Err(FileStoreError::Check(
                "bad mini-player theme name".to_owned(),
            ));
        }
        std::fs::read(self.dir.join(name)).map_err(|e| FileStoreError::Io(e.to_string()))
    }

    pub fn read_asset_bytes(&self, name: &str) -> Option<Vec<u8>> {
        if !is_served_name(name) {
            return None;
        }
        std::fs::read(self.dir.join(name)).ok()
    }

    pub fn missing_files(&self, installed: &InstalledVersion) -> bool {
        installed
            .file_names()
            .into_iter()
            .any(|name| !self.dir.join(name).exists())
    }
}

fn has_len(path: &Path, len: usize) -> bool {
    std::fs::metadata(path).is_ok_and(|meta| meta.len() == len as u64)
}
