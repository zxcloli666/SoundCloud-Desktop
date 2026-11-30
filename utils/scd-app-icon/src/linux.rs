use std::path::{Path, PathBuf};

use image::RgbaImage;

use crate::driver::IconDriver;
use crate::hicolor;

struct LinuxDriver {
    xdg_data_dir: Option<PathBuf>,
}

impl IconDriver for LinuxDriver {
    fn apply(&self, icon: Option<&RgbaImage>) -> Result<(), String> {
        if self.xdg_data_dir.is_none() && is_sandboxed() {
            return Ok(());
        }
        let xdg = match &self.xdg_data_dir {
            Some(dir) => dir.clone(),
            None => dirs::data_dir().ok_or_else(|| "xdg data dir is unavailable".to_owned())?,
        };
        hicolor::write_icons(&xdg.join("icons"), icon)
    }
}

pub(crate) fn create(xdg_data_dir: Option<PathBuf>) -> Box<dyn IconDriver> {
    Box::new(LinuxDriver { xdg_data_dir })
}

fn is_sandboxed() -> bool {
    Path::new("/.flatpak-info").exists() || std::env::var_os("FLATPAK_ID").is_some()
}
