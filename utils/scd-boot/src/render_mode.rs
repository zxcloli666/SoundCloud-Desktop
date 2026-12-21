use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::env::SavedEnv;

pub const FLAG_FILE: &str = "render_mode.json";
pub const RENDER_MODE_KEY: &str = "render_mode.state";
pub const SAFE_RENDER_ARG: &str = "--safe-render";
pub const SUPPORTED: bool = cfg!(any(windows, target_os = "linux"));

pub const WEBVIEW2_ARGS_ENV: &str = "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS";
pub const WEBVIEW2_DEFAULT_ARGS: &str =
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection";
pub const DISABLE_GPU_ARG: &str = "--disable-gpu";
pub const WEBKIT_DISABLE_COMPOSITING_MODE: &str = "WEBKIT_DISABLE_COMPOSITING_MODE";
pub const WEBKIT_DISABLE_DMABUF_RENDERER: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Default, Serialize, Deserialize)]
#[serde(default, rename_all = "snake_case")]
struct Flag {
    #[serde(alias = "softwareRendering")]
    software_rendering: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct RenderModeState {
    pub supported: bool,
    pub software_rendering: bool,
    pub safe_render: bool,
    pub restart_required: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct RenderModeSetArgs {
    pub software_rendering: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RenderModeBoot {
    pub launched_software: bool,
    pub safe_render: bool,
}

pub fn has_safe_render_arg<S: AsRef<str>>(args: &[S]) -> bool {
    args.iter().any(|arg| arg.as_ref() == SAFE_RENDER_ARG)
}

pub fn load_flag(data_dir: &Path) -> bool {
    let path = data_dir.join(FLAG_FILE);
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Flag>(&bytes).ok())
        .unwrap_or_default()
        .software_rendering
}

pub fn save_flag_atomic(data_dir: &Path, software_rendering: bool) -> io::Result<()> {
    fs::create_dir_all(data_dir)?;
    let path = data_dir.join(FLAG_FILE);
    let pid = std::process::id();
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = data_dir.join(format!(".{FLAG_FILE}.{pid}.{seq}.tmp"));
    let bytes = serde_json::to_vec(&Flag { software_rendering }).map_err(io::Error::other)?;

    let write_result = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .and_then(|mut file| {
            file.write_all(&bytes)?;
            file.flush()
        });
    if let Err(error) = write_result {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }
    if let Err(error) = fs::rename(&tmp, &path) {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }
    Ok(())
}

pub fn compose_webview2_args(current: Option<&str>) -> Option<String> {
    let current = current.unwrap_or("");
    if current.split_whitespace().any(|arg| arg == DISABLE_GPU_ARG) {
        return None;
    }
    let base = if current.trim().is_empty() {
        WEBVIEW2_DEFAULT_ARGS
    } else {
        current.trim()
    };
    Some(format!("{base} {DISABLE_GPU_ARG}"))
}

pub fn apply_windows_software_env(saved: &mut SavedEnv) {
    let current = std::env::var(WEBVIEW2_ARGS_ENV).ok();
    if let Some(next) = compose_webview2_args(current.as_deref()) {
        saved.apply_force(WEBVIEW2_ARGS_ENV, &next);
    }
}

pub fn apply_linux_software_env(saved: &mut SavedEnv) {
    saved.apply_force(WEBKIT_DISABLE_COMPOSITING_MODE, "1");
    saved.apply_force(WEBKIT_DISABLE_DMABUF_RENDERER, "1");
}

pub fn apply_before_launch<S: AsRef<str>>(
    data_dir: &Path,
    args: &[S],
    saved: &mut SavedEnv,
) -> RenderModeBoot {
    let launched_software = SUPPORTED && load_flag(data_dir);
    let safe_render = SUPPORTED && cfg!(target_os = "linux") && has_safe_render_arg(args);
    if launched_software {
        #[cfg(windows)]
        apply_windows_software_env(saved);
        #[cfg(target_os = "linux")]
        apply_linux_software_env(saved);
        #[cfg(not(any(windows, target_os = "linux")))]
        let _ = saved;
    }
    RenderModeBoot {
        launched_software,
        safe_render,
    }
}

pub fn current_state(data_dir: &Path, boot: RenderModeBoot) -> RenderModeState {
    let software_rendering = SUPPORTED && load_flag(data_dir);
    RenderModeState {
        supported: SUPPORTED,
        software_rendering,
        safe_render: boot.safe_render,
        restart_required: software_rendering != boot.launched_software,
    }
}
