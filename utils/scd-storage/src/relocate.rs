use std::fs::{self, FileTimes, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use sc_cache::Roots;

use crate::all_dirs;
use crate::error::RelocateError;
use crate::types::StorageRelocateProgress;

pub const PART_SUFFIX: &str = ".part";
pub const PROGRESS_INTERVAL: Duration = Duration::from_millis(150);

const AUDIO_SUFFIX: &str = ".audio";
const META_SUFFIX: &str = ".audio.meta.json";

struct Transfer {
    src: PathBuf,
    dst: PathBuf,
    len: u64,
}

pub fn copy_cache(
    from: &Roots,
    to: &Roots,
    mut report: impl FnMut(StorageRelocateProgress),
) -> Result<(), RelocateError> {
    let mut created = Vec::new();
    let result = run_passes(from, to, &mut created, &mut report);
    if result.is_err() {
        for path in created {
            fs::remove_file(path).ok();
        }
    }
    result
}

pub(crate) fn transfer_single(src: PathBuf, dst: PathBuf) -> bool {
    let transfer = Transfer { src, dst, len: 0 };
    transfer_file(&transfer, &mut Vec::new()).is_ok()
}

pub(crate) fn is_cache_artifact(name: &str) -> bool {
    name.ends_with(AUDIO_SUFFIX) || is_meta_file(name)
}

fn is_meta_file(name: &str) -> bool {
    name.ends_with(META_SUFFIX)
}

fn run_passes(
    from: &Roots,
    to: &Roots,
    created: &mut Vec<PathBuf>,
    report: &mut impl FnMut(StorageRelocateProgress),
) -> Result<(), RelocateError> {
    let transfers = plan(from, to, true);
    let mut progress = StorageRelocateProgress {
        total_files: transfers.len(),
        total_bytes: transfers.iter().map(|t| t.len).sum(),
        ..StorageRelocateProgress::default()
    };
    report(progress);
    let mut last_report = Instant::now();
    for transfer in &transfers {
        transfer_file(transfer, created)?;
        progress.files += 1;
        progress.bytes += transfer.len;
        if last_report.elapsed() >= PROGRESS_INTERVAL {
            report(progress);
            last_report = Instant::now();
        }
    }
    report(progress);
    let extra = plan(from, to, false);
    if !extra.is_empty() {
        progress.total_files += extra.len();
        progress.total_bytes += extra.iter().map(|t| t.len).sum::<u64>();
        for transfer in &extra {
            transfer_file(transfer, created)?;
            progress.files += 1;
            progress.bytes += transfer.len;
        }
        report(progress);
    }
    Ok(())
}

fn plan(from: &Roots, to: &Roots, force_meta: bool) -> Vec<Transfer> {
    let mut transfers = Vec::new();
    for (src_dir, dst_dir) in all_dirs(from).into_iter().zip(all_dirs(to)) {
        let Ok(entries) = fs::read_dir(src_dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if !is_cache_artifact(&name_str) {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            let src = entry.path();
            let dst = dst_dir.join(&name);
            if should_skip(&src, &dst, &name_str, &meta, force_meta) {
                continue;
            }
            transfers.push(Transfer {
                src,
                dst,
                len: meta.len(),
            });
        }
    }
    transfers
}

fn should_skip(
    src: &Path,
    dst: &Path,
    name: &str,
    src_meta: &fs::Metadata,
    force_meta: bool,
) -> bool {
    if is_meta_file(name) {
        if force_meta {
            return false;
        }
        return fs::read(src)
            .ok()
            .zip(fs::read(dst).ok())
            .is_some_and(|(a, b)| a == b);
    }
    let Ok(dst_meta) = fs::metadata(dst) else {
        return false;
    };
    dst_meta.len() == src_meta.len() && dst_meta.modified().ok() == src_meta.modified().ok()
}

fn transfer_file(transfer: &Transfer, created: &mut Vec<PathBuf>) -> Result<(), RelocateError> {
    let existed = transfer.dst.exists();
    if !existed && fs::hard_link(&transfer.src, &transfer.dst).is_ok() {
        created.push(transfer.dst.clone());
        return Ok(());
    }
    let mut part = transfer.dst.clone().into_os_string();
    part.push(PART_SUFFIX);
    let part = PathBuf::from(part);
    let copied = fs::copy(&transfer.src, &part).and_then(|_| {
        copy_times(&transfer.src, &part);
        fs::rename(&part, &transfer.dst)
    });
    match copied {
        Ok(()) => {
            if !existed {
                created.push(transfer.dst.clone());
            }
            Ok(())
        }
        Err(err) if err.kind() == ErrorKind::NotFound && !transfer.src.exists() => {
            fs::remove_file(&part).ok();
            Ok(())
        }
        Err(err) => {
            fs::remove_file(&part).ok();
            Err(RelocateError::from_io(&err))
        }
    }
}

fn copy_times(src: &Path, dst: &Path) {
    let Ok(meta) = fs::metadata(src) else {
        return;
    };
    let mut times = FileTimes::new();
    if let Ok(accessed) = meta.accessed() {
        times = times.set_accessed(accessed);
    }
    if let Ok(modified) = meta.modified() {
        times = times.set_modified(modified);
    }
    let _ = OpenOptions::new()
        .write(true)
        .open(dst)
        .and_then(|file| file.set_times(times));
}
