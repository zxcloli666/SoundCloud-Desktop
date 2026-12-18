use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use image::RgbaImage;

use crate::platform::atomic_write;

pub(crate) const SIZES: [u32; 6] = [32, 48, 64, 128, 256, 512];
const PNG_NAME: &str = "soundcloud-desktop.png";
const SYSTEM_INDEX_THEME: &str = "/usr/share/icons/hicolor/index.theme";
const FALLBACK_INDEX_THEME: &str = "\
[Icon Theme]
Name=Hicolor
Comment=Fallback icon theme
Hidden=true
Directories=32x32/apps,48x48/apps,64x64/apps,128x128/apps,256x256/apps,512x512/apps

[32x32/apps]
Size=32
Context=Applications
Type=Fixed

[48x48/apps]
Size=48
Context=Applications
Type=Fixed

[64x64/apps]
Size=64
Context=Applications
Type=Fixed

[128x128/apps]
Size=128
Context=Applications
Type=Fixed

[256x256/apps]
Size=256
Context=Applications
Type=Fixed

[512x512/apps]
Size=512
Context=Applications
Type=Fixed
";

pub(crate) fn write_icons(icons_dir: &Path, chosen: Option<&RgbaImage>) -> Result<(), String> {
    if chosen.is_some() {
        ensure_index_theme(&icons_dir.join("hicolor"))?;
    }
    for size in SIZES {
        let path = icon_file(icons_dir, size);
        write_size(&path, size, chosen)?;
    }
    refresh_theme_cache(&icons_dir.join("hicolor"));
    Ok(())
}

pub(crate) fn icon_file(icons_dir: &Path, size: u32) -> PathBuf {
    icons_dir
        .join("hicolor")
        .join(format!("{size}x{size}"))
        .join("apps")
        .join(PNG_NAME)
}

fn ensure_index_theme(hicolor_dir: &Path) -> Result<(), String> {
    let dest = hicolor_dir.join("index.theme");
    if dest.is_file() {
        return Ok(());
    }
    let content = std::fs::read(SYSTEM_INDEX_THEME)
        .unwrap_or_else(|_| FALLBACK_INDEX_THEME.as_bytes().to_vec());
    atomic_write(&dest, &content)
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

fn refresh_theme_cache(hicolor_dir: &Path) {
    #[cfg(target_os = "linux")]
    {
        use std::process::{Command, Stdio};

        if !hicolor_dir.is_dir() {
            return;
        }
        let _ = Command::new("gtk-update-icon-cache")
            .args(["-f", "-t"])
            .arg(hicolor_dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(target_os = "linux"))]
    let _ = hicolor_dir;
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
        assert!(icons.join("hicolor/index.theme").is_file());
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
