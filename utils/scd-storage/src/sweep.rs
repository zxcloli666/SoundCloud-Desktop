use std::fs;
use std::path::{Path, PathBuf};

use sc_cache::Roots;

use crate::all_dirs;
use crate::relocate::{PART_SUFFIX, is_cache_artifact, transfer_single};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RescueOutcome {
    pub rescued_all: bool,
    pub rescued_any: bool,
}

pub fn rescue_saved(from: &Roots, to: &Roots) -> RescueOutcome {
    let Ok(entries) = fs::read_dir(&from.liked) else {
        return RescueOutcome {
            rescued_all: true,
            rescued_any: false,
        };
    };
    if fs::create_dir_all(&to.liked).is_err() {
        return RescueOutcome {
            rescued_all: false,
            rescued_any: false,
        };
    }
    let mut rescued_all = true;
    let mut rescued_any = false;
    for entry in entries.flatten() {
        let name = entry.file_name();
        if !is_cache_artifact(&name.to_string_lossy()) {
            continue;
        }
        let src = entry.path();
        let dst = to.liked.join(&name);
        if dst.exists() {
            fs::remove_file(&src).ok();
        } else if rescue_file(src.clone(), dst) {
            fs::remove_file(&src).ok();
            rescued_any = true;
        } else {
            rescued_all = false;
        }
    }
    RescueOutcome {
        rescued_all,
        rescued_any,
    }
}

fn rescue_file(src: PathBuf, dst: PathBuf) -> bool {
    if fs::metadata(&src).is_err() {
        return !src.exists();
    }
    transfer_single(src, dst)
}

pub fn remove_cache_files(roots: &Roots) {
    for dir in all_dirs(roots) {
        remove_cache_dir(dir);
    }
}

pub fn remove_evictable_files(roots: &Roots) {
    remove_cache_dir(&roots.audio);
    remove_cache_dir(&roots.incoming);
}

fn remove_cache_dir(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if is_cache_artifact(&name) || is_leftover_temp(&name) {
            fs::remove_file(entry.path()).ok();
        }
    }
    fs::remove_dir(dir).ok();
}

fn is_leftover_temp(name: &str) -> bool {
    name.contains(PART_SUFFIX) || name.ends_with(".tmp")
}
