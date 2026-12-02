use std::fs;
use std::path::{Path, PathBuf};

use sc_cache::Roots;

use crate::error::RelocateError;
use crate::{create_roots, probe_writable};

pub const ROOT_FOLDER: &str = "SoundCloud Desktop";

pub fn root_for_pick(picked: &Path) -> PathBuf {
    if picked.file_name().is_some_and(|name| name == ROOT_FOLDER) {
        picked.to_path_buf()
    } else {
        picked.join(ROOT_FOLDER)
    }
}

pub fn same_path(a: &Path, b: &Path) -> bool {
    resolved(a) == resolved(b)
}

pub fn validate_target(active_root: &Path, target_root: &Path) -> Result<(), RelocateError> {
    if is_portal_path(target_root) {
        return Err(RelocateError::Sandboxed);
    }
    let parent = target_root.parent().ok_or(RelocateError::Missing)?;
    if !target_root.is_absolute() || !parent.is_dir() {
        return Err(RelocateError::Missing);
    }
    let active = resolved(active_root);
    let target = resolved(target_root);
    if is_portal_path(&target) {
        return Err(RelocateError::Sandboxed);
    }
    if active == target {
        return Err(RelocateError::Same);
    }
    if target.starts_with(&active) || active.starts_with(&target) {
        return Err(RelocateError::Nested);
    }
    Ok(())
}

pub fn prepare_target(target_root: &Path) -> Result<Roots, RelocateError> {
    let roots = Roots::under(target_root);
    create_roots(&roots).map_err(|e| RelocateError::from_io(&e))?;
    if !probe_writable(target_root) {
        return Err(RelocateError::NotWritable);
    }
    Ok(roots)
}

pub fn is_portal_path_linux(path: &Path) -> bool {
    let mut parts = path.components();
    matches!(parts.next(), Some(std::path::Component::RootDir))
        && parts.next().map(|c| c.as_os_str()) == Some("run".as_ref())
        && parts.next().map(|c| c.as_os_str()) == Some("user".as_ref())
        && parts.next().is_some()
        && parts.next().map(|c| c.as_os_str()) == Some("doc".as_ref())
}

#[cfg(target_os = "linux")]
fn is_portal_path(path: &Path) -> bool {
    is_portal_path_linux(path)
}

#[cfg(not(target_os = "linux"))]
fn is_portal_path(_path: &Path) -> bool {
    false
}

fn resolved(path: &Path) -> PathBuf {
    if let Ok(path) = fs::canonicalize(path) {
        return path;
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => resolved(parent).join(name),
        _ => path.to_path_buf(),
    }
}
