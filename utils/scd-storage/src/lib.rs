pub mod config;
mod error;
mod handle;
pub mod relocate;
mod rpc;
pub mod sweep;
pub mod target;
mod types;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use sc_app::Builder;
use sc_cache::Roots;
use scd_opener::OpenerHandle;

pub use crate::config::{CONFIG_FILE, LocationConfig};
pub use crate::error::RelocateError;
pub use crate::handle::StorageHandle;
pub use crate::relocate::{PART_SUFFIX, PROGRESS_INTERVAL, copy_cache};
pub use crate::sweep::{RescueOutcome, remove_cache_files, remove_evictable_files, rescue_saved};
pub use crate::target::{ROOT_FOLDER, prepare_target, root_for_pick, validate_target};
pub use crate::types::{
    StorageLocationInfo, StoragePickResult, StorageRelocateArgs, StorageRelocateProgress,
};

pub const SLICE_KEY: &str = "storage.location";
pub const PROGRESS_EVENT: &str = "storage.relocate_progress";
pub const AUDIO_DIR: &str = "audio";
pub const LIKED_DIR: &str = "audio_liked";
pub const INCOMING_DIR: &str = "audio_incoming";
pub const PROBE_FILE: &str = ".write-probe";

struct LiveState {
    unavailable_root: Option<PathBuf>,
    pending_root: Option<PathBuf>,
    relocating: bool,
    progress: Option<StorageRelocateProgress>,
}

pub struct StorageLocation {
    config_path: PathBuf,
    config_lock: Mutex<()>,
    default_root: PathBuf,
    active_root: PathBuf,
    configured_root: Option<PathBuf>,
    live: Mutex<LiveState>,
}

impl StorageLocation {
    pub fn init(cache_dir: &Path, data_dir: &Path) -> Self {
        let config_path = config::config_path(data_dir);
        let configured_root = config::load(&config_path).audio_root;
        let active_root = configured_root
            .as_deref()
            .filter(|root| is_usable_root(root))
            .unwrap_or(cache_dir)
            .to_path_buf();
        create_roots(&Roots::under(&active_root)).ok();
        let unavailable_root = configured_root
            .as_ref()
            .filter(|root| **root != active_root)
            .cloned();
        if let Some(missing) = &unavailable_root {
            tracing::warn!(
                configured = %missing.display(),
                active = %active_root.display(),
                "configured audio storage root is unavailable; using fallback"
            );
            remember_fallback(&config_path, &active_root);
        }
        Self {
            config_path,
            config_lock: Mutex::new(()),
            default_root: cache_dir.to_path_buf(),
            active_root,
            configured_root,
            live: Mutex::new(LiveState {
                unavailable_root,
                pending_root: None,
                relocating: false,
                progress: None,
            }),
        }
    }

    pub fn active_root(&self) -> &Path {
        &self.active_root
    }

    pub fn default_root(&self) -> &Path {
        &self.default_root
    }

    pub fn roots(&self) -> Roots {
        Roots::under(&self.active_root)
    }

    pub fn is_unavailable(&self) -> bool {
        self.live_lock().unavailable_root.is_some()
    }

    pub fn has_pending(&self) -> bool {
        self.live_lock().pending_root.is_some()
    }

    pub fn info(&self) -> StorageLocationInfo {
        let live = self.live_lock();
        StorageLocationInfo {
            path: self.active_root.display().to_string(),
            default_path: self.default_root.display().to_string(),
            is_default: self.active_root == self.default_root,
            unavailable_path: live
                .unavailable_root
                .as_ref()
                .map(|root| root.display().to_string()),
            pending_path: live
                .pending_root
                .as_ref()
                .map(|root| root.display().to_string()),
            relocating: live.relocating,
            progress: live.progress,
        }
    }

    pub fn sweep_stale_roots(&self) -> bool {
        let _guard = self
            .config_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut cfg = config::load(&self.config_path);
        let before = (cfg.stale_roots.len(), cfg.fallback_roots.len());
        let mut rescued_any = false;
        cfg.stale_roots.retain(|root| {
            let (done, rescued) = self.sweep_root(root);
            rescued_any |= rescued;
            !done
        });
        if !self.is_unavailable() {
            cfg.fallback_roots.retain(|root| {
                let (done, rescued) = self.sweep_root(root);
                rescued_any |= rescued;
                !done
            });
        }
        if (cfg.stale_roots.len(), cfg.fallback_roots.len()) != before {
            config::save(&self.config_path, &cfg).ok();
        }
        rescued_any
    }

    pub fn commit(&self, target_root: &Path) -> io::Result<()> {
        let _guard = self
            .config_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut cfg = config::load(&self.config_path);
        let mut stale: Vec<PathBuf> = std::mem::take(&mut cfg.stale_roots);
        stale.append(&mut cfg.fallback_roots);
        let prev_pending = self.live_lock().pending_root.clone();
        if let Some(prev) = prev_pending
            && !target::same_path(&prev, target_root)
        {
            stale.push(prev);
        }
        stale.push(self.active_root.clone());
        stale.retain(|root| !target::same_path(root, target_root));
        stale.sort();
        stale.dedup();
        let audio_root = (!target::same_path(target_root, &self.default_root))
            .then(|| target_root.to_path_buf());
        config::save(
            &self.config_path,
            &LocationConfig {
                audio_root,
                stale_roots: stale,
                fallback_roots: Vec::new(),
            },
        )?;
        let mut live = self.live_lock();
        if target::same_path(target_root, &self.active_root) {
            live.pending_root = None;
            live.unavailable_root = None;
        } else {
            live.pending_root = Some(target_root.to_path_buf());
        }
        Ok(())
    }

    pub(crate) fn begin_relocate(&self) -> bool {
        let mut live = self.live_lock();
        if live.relocating {
            return false;
        }
        live.relocating = true;
        live.progress = None;
        true
    }

    pub(crate) fn set_progress(&self, progress: Option<StorageRelocateProgress>) -> bool {
        let mut live = self.live_lock();
        if live.progress == progress {
            return false;
        }
        live.progress = progress;
        true
    }

    pub(crate) fn finish_relocate(&self) {
        let mut live = self.live_lock();
        live.relocating = false;
        live.progress = None;
    }

    fn sweep_root(&self, root: &Path) -> (bool, bool) {
        if self
            .configured_root
            .as_deref()
            .is_some_and(|configured| target::same_path(configured, root))
        {
            return (true, false);
        }
        if target::same_path(root, &self.active_root) || !root.is_dir() {
            return (false, false);
        }
        let stale = Roots::under(root);
        let outcome = sweep::rescue_saved(&stale, &self.roots());
        if !outcome.rescued_all {
            sweep::remove_evictable_files(&stale);
            return (false, outcome.rescued_any);
        }
        sweep::remove_cache_files(&stale);
        if !target::same_path(root, &self.default_root) {
            fs::remove_dir(root).ok();
        }
        (true, outcome.rescued_any)
    }

    fn live_lock(&self) -> MutexGuard<'_, LiveState> {
        self.live.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub fn register(
    app: &mut Builder,
    location: Arc<StorageLocation>,
    opener: OpenerHandle,
) -> StorageHandle {
    let slice = app.slice(SLICE_KEY, location.info());
    let progress = app.event(PROGRESS_EVENT);
    let handle = StorageHandle::new(location, opener, slice, progress, app.watch_drawing());
    handle.watch_show(app.runtime());
    app.provide(handle.clone());
    rpc::register_methods(app);
    handle
}

pub(crate) fn all_dirs(roots: &Roots) -> [&PathBuf; 3] {
    [&roots.audio, &roots.liked, &roots.incoming]
}

pub(crate) fn create_roots(roots: &Roots) -> io::Result<()> {
    for dir in all_dirs(roots) {
        fs::create_dir_all(dir)?;
    }
    Ok(())
}

pub(crate) fn probe_writable(root: &Path) -> bool {
    let probe = root.join(PROBE_FILE);
    let ok = fs::write(&probe, b"ok").is_ok();
    fs::remove_file(&probe).ok();
    ok
}

fn remember_fallback(config_path: &Path, fallback_root: &Path) {
    let mut cfg = config::load(config_path);
    if cfg.fallback_roots.iter().any(|root| root == fallback_root) {
        return;
    }
    cfg.fallback_roots.push(fallback_root.to_path_buf());
    config::save(config_path, &cfg).ok();
}

fn is_usable_root(root: &Path) -> bool {
    root.is_dir() && create_roots(&Roots::under(root)).is_ok() && probe_writable(root)
}
