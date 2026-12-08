use std::fs::{self, File};
use std::io::{self, Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use crate::payload_pack::collect_files;
pub use crate::payload_pack::{pack_directory_to_archive, sanitize_relative};

#[derive(Debug, Clone)]
pub enum PayloadSource {
    Embedded {
        archive: &'static [u8],
        uncompressed_bytes: u64,
    },
    Archive(PathBuf),
    Directory(PathBuf),
}

#[derive(Debug, Clone)]
pub struct ExtractReport {
    pub files: Vec<PathBuf>,
    pub bytes_written: u64,
    pub has_uninstaller: bool,
}

#[derive(Debug, Clone)]
pub struct ExtractProgress {
    pub file: String,
    pub done_bytes: u64,
    pub total_bytes: u64,
}

impl PayloadSource {
    pub fn resolve(
        dir: Option<PathBuf>,
        archive: Option<PathBuf>,
        embedded: &'static [u8],
        embedded_raw_bytes: u64,
    ) -> Self {
        if let Some(dir) = dir {
            Self::Directory(dir)
        } else if let Some(archive) = archive {
            Self::Archive(archive)
        } else {
            Self::Embedded {
                archive: embedded,
                uncompressed_bytes: embedded_raw_bytes,
            }
        }
    }

    pub fn estimated_bytes(&self) -> u64 {
        match self {
            Self::Embedded {
                uncompressed_bytes, ..
            } => *uncompressed_bytes,
            Self::Directory(dir) => crate::dir_size_bytes(dir),
            Self::Archive(path) => fs::metadata(path)
                .map(|m| m.len().saturating_mul(2))
                .unwrap_or(0),
        }
    }

    pub fn is_empty(&self) -> bool {
        match self {
            Self::Embedded { archive, .. } => archive.is_empty(),
            Self::Directory(dir) => !dir.is_dir(),
            Self::Archive(path) => !path.is_file(),
        }
    }
}

pub fn extract_payload(
    source: &PayloadSource,
    dest: &Path,
    mut on_progress: impl FnMut(ExtractProgress),
) -> io::Result<ExtractReport> {
    fs::create_dir_all(dest)?;
    match source {
        PayloadSource::Embedded {
            archive,
            uncompressed_bytes,
        } => {
            if archive.is_empty() {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "installer built without embedded payload",
                ));
            }
            extract_tar_zst(
                Cursor::new(*archive),
                dest,
                *uncompressed_bytes,
                &mut on_progress,
            )
        }
        PayloadSource::Archive(path) => extract_tar_zst(
            File::open(path)?,
            dest,
            source.estimated_bytes(),
            &mut on_progress,
        ),
        PayloadSource::Directory(dir) => copy_directory(dir, dest, &mut on_progress),
    }
}

fn extract_tar_zst<R: Read>(
    reader: R,
    dest: &Path,
    total_bytes: u64,
    on_progress: &mut impl FnMut(ExtractProgress),
) -> io::Result<ExtractReport> {
    let decoder = zstd::Decoder::new(reader)?;
    let mut archive = tar::Archive::new(decoder);
    let mut files = Vec::new();
    let mut done_bytes = 0u64;
    let mut has_uninstaller = false;

    for entry in archive.entries()? {
        let mut entry = entry?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let rel = sanitize_relative(&entry.path()?)?;
        let target = dest.join(&rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let display = rel.to_string_lossy().replace('/', "\\");
        let mut out = open_for_overwrite(&target)?;
        copy_with_progress(
            &mut entry,
            &mut out,
            &display,
            &mut done_bytes,
            total_bytes,
            on_progress,
        )?;
        if rel
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case(crate::UNINSTALLER_BINARY))
        {
            has_uninstaller = true;
        }
        files.push(rel);
    }

    Ok(ExtractReport {
        files,
        bytes_written: done_bytes,
        has_uninstaller,
    })
}

fn copy_directory(
    src: &Path,
    dest: &Path,
    on_progress: &mut impl FnMut(ExtractProgress),
) -> io::Result<ExtractReport> {
    let mut items = Vec::new();
    collect_files(src, src, &mut items)?;
    items.sort();
    let total_bytes: u64 = items
        .iter()
        .filter_map(|(_, full)| fs::metadata(full).ok().map(|m| m.len()))
        .sum();
    let mut done_bytes = 0u64;
    let mut files = Vec::new();
    let mut has_uninstaller = false;

    for (rel, full) in items {
        let rel = sanitize_relative(&rel)?;
        let target = dest.join(&rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let display = rel.to_string_lossy().replace('/', "\\");
        let mut reader = File::open(&full)?;
        let mut out = open_for_overwrite(&target)?;
        copy_with_progress(
            &mut reader,
            &mut out,
            &display,
            &mut done_bytes,
            total_bytes,
            on_progress,
        )?;
        if rel
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case(crate::UNINSTALLER_BINARY))
        {
            has_uninstaller = true;
        }
        files.push(rel);
    }

    Ok(ExtractReport {
        files,
        bytes_written: done_bytes,
        has_uninstaller,
    })
}

fn copy_with_progress<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    display: &str,
    done_bytes: &mut u64,
    total_bytes: u64,
    on_progress: &mut impl FnMut(ExtractProgress),
) -> io::Result<u64> {
    let mut buf = [0u8; 64 * 1024];
    let mut written = 0u64;
    let mut last_report = 0u64;
    on_progress(ExtractProgress {
        file: display.to_owned(),
        done_bytes: *done_bytes,
        total_bytes: total_bytes.max(*done_bytes),
    });
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        writer.write_all(&buf[..n])?;
        written = written.saturating_add(n as u64);
        *done_bytes = done_bytes.saturating_add(n as u64);
        if done_bytes.saturating_sub(last_report) >= 256 * 1024 {
            last_report = *done_bytes;
            on_progress(ExtractProgress {
                file: display.to_owned(),
                done_bytes: *done_bytes,
                total_bytes: total_bytes.max(*done_bytes),
            });
        }
    }
    writer.flush()?;
    on_progress(ExtractProgress {
        file: display.to_owned(),
        done_bytes: *done_bytes,
        total_bytes: total_bytes.max(*done_bytes),
    });
    Ok(written)
}

fn open_for_overwrite(path: &Path) -> io::Result<File> {
    let mut last_err = None;
    for attempt in 0..16 {
        match File::create(path) {
            Ok(file) => return Ok(file),
            Err(err) => {
                last_err = Some(err);
                if attempt < 15 {
                    thread::sleep(Duration::from_millis(250));
                }
            }
        }
    }
    Err(last_err.unwrap_or_else(|| io::Error::other("cannot overwrite target file")))
}
