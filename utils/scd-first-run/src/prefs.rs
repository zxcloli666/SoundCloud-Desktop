use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const PREFS_FILE: &str = "first-run.json";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "snake_case")]
pub struct FirstRunPrefs {
    #[serde(alias = "skipMoveToApplications")]
    pub skip_move_to_applications: bool,
    #[serde(alias = "skipAppimageIntegration")]
    pub skip_appimage_integration: bool,
}

pub fn prefs_path(data_dir: &Path) -> PathBuf {
    data_dir.join(PREFS_FILE)
}

pub fn load_prefs(data_dir: &Path) -> FirstRunPrefs {
    let path = prefs_path(data_dir);
    let Ok(bytes) = fs::read(&path) else {
        return FirstRunPrefs::default();
    };
    serde_json::from_slice(&bytes).unwrap_or_default()
}

pub fn save_prefs(data_dir: &Path, prefs: &FirstRunPrefs) -> io::Result<()> {
    fs::create_dir_all(data_dir)?;
    let path = prefs_path(data_dir);
    let tmp = data_dir.join(format!("{PREFS_FILE}.tmp.{}", std::process::id()));
    let bytes = serde_json::to_vec_pretty(prefs).map_err(io::Error::other)?;
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, &path)
}
