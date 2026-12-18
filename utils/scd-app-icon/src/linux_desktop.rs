use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use image::RgbaImage;
use sha2::{Digest, Sha256};

use crate::platform::atomic_write;

const DESKTOP_NAME: &str = "soundcloud-desktop.desktop";
const DEFAULT_ICON_NAME: &str = "soundcloud-desktop";
const MANAGED_MARKER: &str = "# managed-icon-override=soundcloud-desktop";
const PNG_PREFIX: &str = "app-icon-";
const PNG_SUFFIX: &str = ".png";
const SYSTEM_DESKTOP_PATHS: [&str; 2] = [
    "/usr/share/applications/soundcloud-desktop.desktop",
    "/usr/local/share/applications/soundcloud-desktop.desktop",
];

pub(crate) fn is_appimage_install(xdg_data_dir: &Path) -> bool {
    if std::env::var_os("APPIMAGE").is_some() {
        return true;
    }
    let user_desktop = user_desktop_path(xdg_data_dir);
    std::fs::read_to_string(&user_desktop)
        .map(|text| !is_managed_override(&text))
        .unwrap_or(false)
}

pub(crate) fn write_versioned_png(
    data_dir: &Path,
    icon: &RgbaImage,
    reuse_existing: bool,
    seq: u64,
) -> Result<PathBuf, String> {
    let png = sc_app_icon::encode(&sc_app_icon::fit(icon, 256)).map_err(|e| e.to_string())?;
    let sha = hex::encode(&Sha256::digest(&png)[..6]);
    if reuse_existing && let Some(existing) = find_by_hash(data_dir, &sha) {
        return Ok(existing);
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let path = data_dir.join(format!("{PNG_PREFIX}{sha}-{stamp:x}-{seq}{PNG_SUFFIX}"));
    atomic_write(&path, &png)?;
    Ok(path)
}

pub(crate) fn remove_other_pngs(data_dir: &Path, keep: Option<&Path>) {
    let Ok(entries) = std::fs::read_dir(data_dir) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        if is_versioned_png(&path) && Some(path.as_path()) != keep {
            let _ = std::fs::remove_file(path);
        }
    }
}

pub(crate) fn sync_desktop_entry(
    xdg_data_dir: &Path,
    icon_path: Option<&Path>,
) -> Result<(), String> {
    let user_path = user_desktop_path(xdg_data_dir);
    let existing = std::fs::read_to_string(&user_path).ok();

    match icon_path {
        Some(path) => {
            let icon_value = path.to_string_lossy();
            let (base, add_marker) = match existing {
                Some(text) => (text, false),
                None => match read_system_desktop() {
                    Some(text) => (text, true),
                    None => return Ok(()),
                },
            };
            let updated = rewrite_icon_line(&base, &icon_value, add_marker);
            atomic_write(&user_path, updated.as_bytes())?;
            refresh_desktop_caches(xdg_data_dir);
        }
        None => {
            let Some(text) = existing else {
                return Ok(());
            };
            if is_managed_override(&text) {
                match std::fs::remove_file(&user_path) {
                    Err(error) if error.kind() != ErrorKind::NotFound => {
                        return Err(error.to_string());
                    }
                    _ => {}
                }
            } else {
                let restored = rewrite_icon_line(&text, DEFAULT_ICON_NAME, false);
                if restored != text {
                    atomic_write(&user_path, restored.as_bytes())?;
                }
            }
            refresh_desktop_caches(xdg_data_dir);
        }
    }
    Ok(())
}

fn user_desktop_path(xdg_data_dir: &Path) -> PathBuf {
    xdg_data_dir.join("applications").join(DESKTOP_NAME)
}

fn read_system_desktop() -> Option<String> {
    SYSTEM_DESKTOP_PATHS
        .iter()
        .find_map(|path| std::fs::read_to_string(path).ok())
}

fn is_managed_override(content: &str) -> bool {
    content.lines().any(|line| line.trim() == MANAGED_MARKER)
}

fn rewrite_icon_line(content: &str, icon_value: &str, add_marker: bool) -> String {
    let mut lines: Vec<String> = Vec::new();
    if add_marker && !is_managed_override(content) {
        lines.push(MANAGED_MARKER.to_owned());
    }
    let mut in_main = false;
    let mut replaced = false;
    for raw in content.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_main && !replaced {
                lines.push(format!("Icon={icon_value}"));
                replaced = true;
            }
            in_main = trimmed == "[Desktop Entry]";
            lines.push(raw.to_owned());
            continue;
        }
        if in_main && trimmed.starts_with("Icon=") {
            lines.push(format!("Icon={icon_value}"));
            replaced = true;
        } else {
            lines.push(raw.to_owned());
        }
    }
    if in_main && !replaced {
        lines.push(format!("Icon={icon_value}"));
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

fn find_by_hash(data_dir: &Path, sha: &str) -> Option<PathBuf> {
    let prefix = format!("{PNG_PREFIX}{sha}-");
    let mut matches: Vec<PathBuf> = std::fs::read_dir(data_dir)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(&prefix) && name.ends_with(PNG_SUFFIX))
        })
        .collect();
    matches.sort();
    matches.pop()
}

fn is_versioned_png(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(PNG_PREFIX) && name.ends_with(PNG_SUFFIX))
}

fn refresh_desktop_caches(xdg_data_dir: &Path) {
    #[cfg(target_os = "linux")]
    {
        use std::process::{Command, Stdio};

        let apps_dir = xdg_data_dir.join("applications");
        if apps_dir.is_dir() {
            let _ = Command::new("update-desktop-database")
                .arg(&apps_dir)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        for cmd in ["kbuildsycoca6", "kbuildsycoca5"] {
            if Command::new(cmd)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok()
            {
                break;
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = xdg_data_dir;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_icon_line_only_in_main_desktop_section() {
        let src = "[Desktop Entry]\nName=SoundCloud\nIcon=soundcloud-desktop\nExec=sc\n\n[Desktop Action safe]\nName=Safe\nExec=sc --safe\n";
        let updated = rewrite_icon_line(src, "/tmp/app-icon-1.png", true);
        assert!(is_managed_override(&updated));
        assert!(updated.contains("Icon=/tmp/app-icon-1.png\n"));
        assert!(!updated.contains("Icon=soundcloud-desktop"));

        let restored = rewrite_icon_line(&updated, DEFAULT_ICON_NAME, false);
        assert!(restored.contains("Icon=soundcloud-desktop\n"));
    }

    #[test]
    fn appimage_user_desktop_restores_icon_name_instead_of_deleting_file() {
        let dir = tempfile::tempdir().unwrap();
        let xdg = dir.path().join("xdg");
        let apps = xdg.join("applications");
        std::fs::create_dir_all(&apps).unwrap();
        let entry = apps.join(DESKTOP_NAME);
        std::fs::write(
            &entry,
            "[Desktop Entry]\nName=SoundCloud\nExec=/opt/sc.AppImage\nIcon=soundcloud-desktop\n",
        )
        .unwrap();

        assert!(is_appimage_install(&xdg));
        sync_desktop_entry(&xdg, Some(Path::new("/tmp/custom.png"))).unwrap();
        let after_set = std::fs::read_to_string(&entry).unwrap();
        assert!(after_set.contains("Icon=/tmp/custom.png"));
        assert!(!is_managed_override(&after_set));

        sync_desktop_entry(&xdg, None).unwrap();
        assert!(entry.is_file());
        let after_reset = std::fs::read_to_string(&entry).unwrap();
        assert!(after_reset.contains("Icon=soundcloud-desktop"));
    }

    #[test]
    fn versioned_png_mints_unique_paths_reuses_same_hash_and_cleans_old() {
        let dir = tempfile::tempdir().unwrap();
        let a = image::RgbaImage::from_pixel(64, 64, image::Rgba([255, 85, 0, 255]));
        let b = image::RgbaImage::from_pixel(64, 64, image::Rgba([0, 140, 255, 255]));

        let first = write_versioned_png(dir.path(), &a, false, 1).unwrap();
        assert!(first.is_file());
        let reused = write_versioned_png(dir.path(), &a, true, 2).unwrap();
        assert_eq!(reused, first);

        let second = write_versioned_png(dir.path(), &b, false, 3).unwrap();
        assert_ne!(second, first);
        remove_other_pngs(dir.path(), Some(&second));
        assert!(!first.exists());
        assert!(second.is_file());

        remove_other_pngs(dir.path(), None);
        assert!(!second.exists());
    }
}
