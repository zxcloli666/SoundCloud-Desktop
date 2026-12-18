use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use image::RgbaImage;
use sc_app_icon::AppIconPersistence;

use crate::hicolor;
use crate::linux_desktop;
use crate::platform::Platform;

struct LinuxDriver {
    data_dir: PathBuf,
    xdg_data_dir: Option<PathBuf>,
    applied_once: AtomicBool,
    generation: AtomicU64,
}

impl Platform for LinuxDriver {
    fn apply(&self, icon: &RgbaImage, is_default: bool) -> Result<(), String> {
        if self.xdg_data_dir.is_none() && is_sandboxed() {
            return Ok(());
        }
        let xdg = match &self.xdg_data_dir {
            Some(dir) => dir.clone(),
            None => dirs::data_dir().ok_or_else(|| "xdg data dir is unavailable".to_owned())?,
        };
        let is_first = !self.applied_once.swap(true, Ordering::SeqCst);
        let seq = self.generation.fetch_add(1, Ordering::Relaxed) + 1;
        let icons_dir = xdg.join("icons");

        if is_default {
            let keep_hicolor = linux_desktop::is_appimage_install(&xdg);
            hicolor::write_icons(&icons_dir, keep_hicolor.then_some(icon))?;
            linux_desktop::sync_desktop_entry(&xdg, None)?;
            linux_desktop::remove_other_pngs(&self.data_dir, None);
            return Ok(());
        }

        hicolor::write_icons(&icons_dir, Some(icon))?;
        let versioned = linux_desktop::write_versioned_png(&self.data_dir, icon, is_first, seq)?;
        linux_desktop::sync_desktop_entry(&xdg, Some(&versioned))?;
        linux_desktop::remove_other_pngs(&self.data_dir, Some(&versioned));
        Ok(())
    }

    fn persistence(&self) -> AppIconPersistence {
        if self.xdg_data_dir.is_none() && is_sandboxed() {
            AppIconPersistence::SandboxManaged
        } else {
            AppIconPersistence::Persistent
        }
    }
}

pub(crate) fn create(data_dir: PathBuf, xdg_data_dir: Option<PathBuf>) -> Box<dyn Platform> {
    Box::new(LinuxDriver {
        data_dir,
        xdg_data_dir,
        applied_once: AtomicBool::new(false),
        generation: AtomicU64::new(0),
    })
}

fn is_sandboxed() -> bool {
    Path::new("/.flatpak-info").exists() || std::env::var_os("FLATPAK_ID").is_some()
}
