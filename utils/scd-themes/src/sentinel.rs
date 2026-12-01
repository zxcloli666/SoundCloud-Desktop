use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use rand::RngCore;

pub const RELOAD_MARK: &str = "reload";
pub const ALIVE_FRESH_MS: u64 = 5_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentinelEntry {
    pub id: String,
    pub hash: String,
    pub reload: bool,
}

pub fn sentinel_text(id: &str, hash: &str, page: &str) -> String {
    format!("{id} {hash} {page}")
}

pub fn parse_sentinel(text: &str) -> Option<SentinelEntry> {
    let mut parts = text.trim().split(' ');
    let id = parts.next().filter(|s| !s.is_empty())?;
    let hash = parts.next().filter(|s| !s.is_empty())?;
    let reload = parts.any(|part| part == RELOAD_MARK);
    Some(SentinelEntry {
        id: id.to_owned(),
        hash: hash.to_owned(),
        reload,
    })
}

pub fn crashed_theme(
    sentinel: Option<&SentinelEntry>,
    active_id: Option<&str>,
    hash: Option<&str>,
) -> bool {
    let (Some(sentinel), Some(active_id), Some(hash)) = (sentinel, active_id, hash) else {
        return false;
    };
    !sentinel.reload && sentinel.id == active_id && sentinel.hash == hash
}

pub fn sentinel_path(data_dir: &Path) -> PathBuf {
    data_dir.join("themes").join("applying")
}

struct SentinelState {
    written: Option<String>,
    alive_at_ms: Option<u64>,
}

pub struct Sentinel {
    path: PathBuf,
    page: String,
    file_lock: Mutex<()>,
    state: Mutex<SentinelState>,
}

impl Sentinel {
    pub fn new(data_dir: &Path) -> Self {
        let mut bytes = [0u8; 6];
        rand::rng().fill_bytes(&mut bytes);
        Self::with_page(data_dir, hex::encode(bytes))
    }

    pub fn with_page(data_dir: &Path, page: impl Into<String>) -> Self {
        Self {
            path: sentinel_path(data_dir),
            page: page.into(),
            file_lock: Mutex::new(()),
            state: Mutex::new(SentinelState {
                written: None,
                alive_at_ms: None,
            }),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn page(&self) -> &str {
        &self.page
    }

    pub fn read_raw(&self) -> String {
        let _guard = self
            .file_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        read_file(&self.path)
    }

    pub fn read(&self) -> Option<SentinelEntry> {
        parse_sentinel(&self.read_raw())
    }

    pub fn write_raw(&self, text: &str) -> io::Result<()> {
        let _guard = self
            .file_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        write_file(&self.path, text)
    }

    pub fn write_applying(&self, id: &str, hash: &str) -> io::Result<String> {
        let text = sentinel_text(id, hash, &self.page);
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.alive_at_ms = None;
            state.written = Some(text.clone());
        }
        self.write_raw(&text)?;
        Ok(text)
    }

    pub fn clear_expected(&self, expected: Option<&str>) -> io::Result<bool> {
        let _guard = self
            .file_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(expected) = expected
            && read_file(&self.path) != expected
        {
            return Ok(false);
        }
        remove_file(&self.path).map(|()| true)
    }

    pub fn clear_own(&self) -> io::Result<bool> {
        let expected = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.written.take()
        };
        self.clear_expected(expected.as_deref())
    }

    pub fn clear_any(&self) -> io::Result<bool> {
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.written = None;
        }
        self.clear_expected(None)
    }

    pub fn mark_reload_expected(&self, expected: &str) -> io::Result<bool> {
        let _guard = self
            .file_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if expected.is_empty() || read_file(&self.path) != expected {
            return Ok(false);
        }
        write_file(&self.path, &format!("{expected} {RELOAD_MARK}")).map(|()| true)
    }

    pub fn mark_reload(&self) -> io::Result<bool> {
        let expected = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .written
            .clone();
        match expected {
            Some(text) => self.mark_reload_expected(&text),
            None => Ok(false),
        }
    }

    pub fn holds(&self, id: &str, hash: &str) -> bool {
        let expected = sentinel_text(id, hash, &self.page);
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .written
            .as_deref()
            == Some(expected.as_str())
    }

    pub fn report_alive(&self, alive: bool, now_mono_ms: u64) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.alive_at_ms = alive.then_some(now_mono_ms);
    }

    pub fn clear_if_alive(&self, hidden: bool, now_mono_ms: u64) -> io::Result<bool> {
        let alive = {
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state
                .alive_at_ms
                .is_some_and(|at| hidden || now_mono_ms.saturating_sub(at) < ALIVE_FRESH_MS)
        };
        if alive { self.clear_any() } else { Ok(false) }
    }
}

fn read_file(path: &Path) -> String {
    std::fs::read_to_string(path)
        .map(|text| text.trim().to_owned())
        .unwrap_or_default()
}

fn write_file(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

fn remove_file(path: &Path) -> io::Result<()> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
