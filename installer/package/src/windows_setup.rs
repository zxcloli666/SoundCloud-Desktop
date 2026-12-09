use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{APP_NAME, repo_root, run_command, strip_v_prefix};

pub fn build_windows_setup(
    app_exe: &Path,
    uninstall_exe: &Path,
    version: &str,
    out_dir: &Path,
    target_dir: Option<&Path>,
) -> Result<PathBuf, String> {
    let clean_ver = strip_v_prefix(version);
    fs::create_dir_all(out_dir).map_err(|e| format!("mkdir {}: {e}", out_dir.display()))?;

    let payload = tempfile::tempdir().map_err(|e| format!("tempdir: {e}"))?;
    fs::copy(app_exe, payload.path().join("soundcloud-desktop.exe"))
        .map_err(|e| format!("copy app exe {}: {e}", app_exe.display()))?;
    fs::copy(uninstall_exe, payload.path().join("uninstall.exe"))
        .map_err(|e| format!("copy uninstall exe {}: {e}", uninstall_exe.display()))?;

    let root = repo_root();
    let mut cmd = Command::new("cargo");
    cmd.current_dir(&root)
        .args([
            "build",
            "--release",
            "--locked",
            "-p",
            "scd-installer-windows",
            "--bin",
            "soundcloud-setup",
        ])
        .env("SCD_SETUP_PAYLOAD_DIR", payload.path())
        .env("SCD_SETUP_VERSION", clean_ver);
    if let Some(td) = target_dir {
        cmd.env("CARGO_TARGET_DIR", td);
    }
    run_command(&mut cmd, "cargo build soundcloud-setup")?;

    let resolved_target = target_dir
        .map(Path::to_path_buf)
        .or_else(|| std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from))
        .unwrap_or_else(|| root.join("target"));
    let built = resolved_target.join("release").join("soundcloud-setup.exe");
    if !built.is_file() {
        return Err(format!("expected built setup at {}", built.display()));
    }
    let dest = out_dir.join(format!("{APP_NAME}_x64-setup.exe"));
    fs::copy(&built, &dest)
        .map_err(|e| format!("copy {} -> {}: {e}", built.display(), dest.display()))?;
    Ok(dest)
}
