use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use image::RgbaImage;

use crate::platform::atomic_write;

pub(crate) const SIZES: [u32; 5] = [32, 64, 128, 256, 512];
const PNG_NAME: &str = "soundcloud-desktop.png";

pub(crate) fn write_icons(icons_dir: &Path, chosen: Option<&RgbaImage>) -> Result<(), String> {
    for size in SIZES {
        let path = icon_file(icons_dir, size);
        write_size(&path, size, chosen)?;
    }
    Ok(())
}

pub(crate) fn icon_file(icons_dir: &Path, size: u32) -> PathBuf {
    icons_dir
        .join("hicolor")
        .join(format!("{size}x{size}"))
        .join("apps")
        .join(PNG_NAME)
}

fn write_size(file: &Path, size: u32, chosen: Option<&RgbaImage>) -> Result<(), String> {
    let Some(chosen) = chosen else {
        return remove_if_present(file);
    };
    let png =
        sc_app_icon::encode(&sc_app_icon::fit(chosen, size)).map_err(|error| error.to_string())?;
    if std::fs::read(file).is_ok_and(|saved| saved == png) {
        return Ok(());
    }
    atomic_write(file, &png)
}

fn remove_if_present(path: &Path) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.to_string()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn every_size_of_the_package_icon_is_covered_and_taken_back() {
        let dir = tempfile::tempdir().unwrap();
        let icons = dir.path().join("icons");
        let icon = RgbaImage::from_pixel(512, 512, Rgba([1, 2, 3, 255]));
        write_icons(&icons, Some(&icon)).unwrap();
        for size in SIZES {
            let saved =
                sc_app_icon::decode(&std::fs::read(icon_file(&icons, size)).unwrap()).unwrap();
            assert_eq!(saved.dimensions(), (size, size));
        }
        write_icons(&icons, None).unwrap();
        write_icons(&icons, None).unwrap();
        assert!(SIZES.iter().all(|size| !icon_file(&icons, *size).exists()));
    }
}
