use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::{ExtendedColorType, RgbaImage};
use sha2::{Digest, Sha256};

use crate::platform::atomic_write;

pub(crate) const SIZES: [u32; 9] = [16, 20, 24, 32, 40, 48, 64, 128, 256];
const PREFIX: &str = "app-icon-";
const SUFFIX: &str = ".ico";

pub(crate) fn write(
    data_dir: &Path,
    chosen: &RgbaImage,
    reuse_existing: bool,
    seq: u64,
) -> Result<PathBuf, String> {
    let ico = encode(chosen).map_err(|error| error.to_string())?;
    let sha = hex::encode(&Sha256::digest(&ico)[..6]);
    if reuse_existing && let Some(existing) = find_by_hash(data_dir, &sha) {
        return Ok(existing);
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let file = data_dir.join(format!("{PREFIX}{sha}-{stamp:x}-{seq}{SUFFIX}"));
    atomic_write(&file, &ico)?;
    Ok(file)
}

pub(crate) fn remove_others(data_dir: &Path, keep: Option<&Path>) {
    let Ok(entries) = std::fs::read_dir(data_dir) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        if is_icon(&path) && Some(path.as_path()) != keep {
            let _ = std::fs::remove_file(path);
        }
    }
}

pub(crate) fn encode(chosen: &RgbaImage) -> image::ImageResult<Vec<u8>> {
    let frames = SIZES
        .iter()
        .map(|size| {
            let frame = sc_app_icon::fit(chosen, *size);
            IcoFrame::as_png(frame.as_raw(), *size, *size, ExtendedColorType::Rgba8)
        })
        .collect::<image::ImageResult<Vec<_>>>()?;
    let mut ico = Vec::new();
    IcoEncoder::new(&mut ico).encode_images(&frames)?;
    Ok(ico)
}

fn find_by_hash(data_dir: &Path, sha: &str) -> Option<PathBuf> {
    let exact_prefix = format!("{PREFIX}{sha}");
    let entries = std::fs::read_dir(data_dir).ok()?;
    let mut matches: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    name.starts_with(&exact_prefix)
                        && name.ends_with(SUFFIX)
                        && (name.len() == exact_prefix.len() + SUFFIX.len()
                            || name.as_bytes().get(exact_prefix.len()) == Some(&b'-'))
                })
        })
        .collect();
    matches.sort();
    matches.pop()
}

fn is_icon(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(PREFIX) && name.ends_with(SUFFIX))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgba};

    #[test]
    fn switching_mints_unique_paths_and_startup_reuses_same_hash() {
        let dir = tempfile::tempdir().unwrap();
        let icon = |shade| RgbaImage::from_pixel(512, 512, Rgba([shade, 0, 0, 255]));
        let first = write(dir.path(), &icon(1), true, 1).unwrap();
        let reused = write(dir.path(), &icon(1), true, 2).unwrap();
        assert_eq!(first, reused);

        let second = write(dir.path(), &icon(2), false, 3).unwrap();
        assert_ne!(first, second);
        let back_to_first = write(dir.path(), &icon(1), false, 4).unwrap();
        assert_ne!(first, back_to_first);

        remove_others(dir.path(), Some(&back_to_first));
        assert!(!first.exists());
        assert!(!second.exists());
        assert!(back_to_first.exists());

        remove_others(dir.path(), None);
        assert!(!back_to_first.exists());
    }

    #[test]
    fn encodes_all_expected_sizes_as_decodable_ico() {
        let source = RgbaImage::from_pixel(128, 128, Rgba([10, 20, 30, 255]));
        let bytes = encode(&source).unwrap();
        assert_eq!(bytes[..6], [0, 0, 1, 0, SIZES.len() as u8, 0]);

        let expected_widths: Vec<u8> = SIZES
            .iter()
            .map(|&size| if size >= 256 { 0 } else { size as u8 })
            .collect();
        let actual_widths: Vec<u8> = (0..SIZES.len())
            .map(|index| bytes[6 + index * 16])
            .collect();
        assert_eq!(actual_widths, expected_widths);

        let decoded = image::load_from_memory_with_format(&bytes, ImageFormat::Ico).unwrap();
        assert_eq!(decoded.width(), 256);
        assert_eq!(decoded.height(), 256);
    }
}
