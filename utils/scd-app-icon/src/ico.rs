use std::path::{Path, PathBuf};

use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::{ExtendedColorType, RgbaImage};
use sha2::{Digest, Sha256};

use crate::picture;
use crate::platform::atomic_write;

pub(crate) const SIZES: [u32; 7] = [16, 20, 24, 32, 48, 64, 256];
const PREFIX: &str = "app-icon-";
const SUFFIX: &str = ".ico";

pub(crate) fn write(data_dir: &Path, chosen: &RgbaImage) -> Result<PathBuf, String> {
    let ico = encode(chosen).map_err(|error| error.to_string())?;
    let sha = hex::encode(&Sha256::digest(&ico)[..6]);
    let file = data_dir.join(format!("{PREFIX}{sha}{SUFFIX}"));
    if !file.exists() {
        atomic_write(&file, &ico)?;
    }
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
            let frame = picture::fit(chosen, *size);
            IcoFrame::as_png(frame.as_raw(), *size, *size, ExtendedColorType::Rgba8)
        })
        .collect::<image::ImageResult<Vec<_>>>()?;
    let mut ico = Vec::new();
    IcoEncoder::new(&mut ico).encode_images(&frames)?;
    Ok(ico)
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
    fn a_new_icon_gets_a_new_file_and_the_old_one_goes() {
        let dir = tempfile::tempdir().unwrap();
        let icon = |shade| RgbaImage::from_pixel(512, 512, Rgba([shade, 0, 0, 255]));
        let first = write(dir.path(), &icon(1)).unwrap();
        let second = write(dir.path(), &icon(2)).unwrap();
        assert_ne!(first, second);
        assert_eq!(write(dir.path(), &icon(2)).unwrap(), second);

        remove_others(dir.path(), Some(&second));
        assert!(!first.exists());
        let ico = std::fs::read(&second).unwrap();
        assert_eq!(ico[..6], [0, 0, 1, 0, SIZES.len() as u8, 0]);

        remove_others(dir.path(), None);
        assert!(!second.exists());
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
