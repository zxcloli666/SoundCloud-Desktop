use std::ffi::CString;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::mac_detect::{
    MoveContext, classify_bundle_origin, enclosing_app_bundle, parse_hdiutil_mount_points,
};
use crate::mac_process::{quit_running_bundle, relaunch_moved_bundle, schedule_dmg_eject};
use crate::mac_translocate::{resolve_translocated_bundle, run_privileged_move};
use crate::{MAC_APPLICATIONS_DIR, MAC_BUNDLE_ID, MAC_BUNDLE_NAME};

#[derive(Debug, Clone)]
pub struct MoveConfig {
    pub data_dir: PathBuf,
    pub target_dir: PathBuf,
    pub bundle_name: String,
    pub bundle_id: String,
    pub launch_args: Vec<String>,
    pub allow_admin_prompt: bool,
}

impl MoveConfig {
    pub fn system(data_dir: PathBuf, launch_args: Vec<String>) -> Self {
        Self {
            data_dir,
            target_dir: PathBuf::from(MAC_APPLICATIONS_DIR),
            bundle_name: MAC_BUNDLE_NAME.to_owned(),
            bundle_id: MAC_BUNDLE_ID.to_owned(),
            launch_args,
            allow_admin_prompt: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveStage {
    QuittingPrevious,
    Copying,
    RequestingAdmin,
    Relaunching,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoveError {
    AdminCancelled,
    Failed(String),
}

impl std::fmt::Display for MoveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AdminCancelled => f.write_str("administrator prompt cancelled"),
            Self::Failed(msg) => f.write_str(msg),
        }
    }
}

pub fn detect_live_context(exe_path: &Path, config: &MoveConfig) -> Option<MoveContext> {
    let bundle = enclosing_app_bundle(exe_path)?;
    let original = resolve_translocated_bundle(&bundle);
    let dmg_mounts = list_dmg_mount_points();
    let origin = classify_bundle_origin(
        &bundle,
        original.as_deref(),
        dirs::home_dir().as_deref(),
        &config.target_dir,
        &dmg_mounts,
    )?;
    let dest = config.target_dir.join(&config.bundle_name);
    let needs_admin = !is_target_writable(&config.target_dir, &dest);
    Some(MoveContext {
        source_bundle: bundle,
        target_dir: config.target_dir.clone(),
        bundle_name: config.bundle_name.clone(),
        bundle_id: config.bundle_id.clone(),
        origin,
        needs_admin,
    })
}

pub fn execute_move(
    ctx: &MoveContext,
    config: &MoveConfig,
    mut on_stage: impl FnMut(MoveStage),
) -> Result<PathBuf, MoveError> {
    let dest = ctx.destination_bundle();

    on_stage(MoveStage::QuittingPrevious);
    quit_running_bundle(&ctx.bundle_id, &dest);

    on_stage(MoveStage::Copying);
    if is_target_writable(&ctx.target_dir, &dest) {
        match install_bundle_unprivileged(&ctx.source_bundle, &ctx.target_dir, &dest) {
            Ok(()) => {}
            Err(err) if err.kind() == io::ErrorKind::PermissionDenied => {
                run_admin_fallback(ctx, &dest, config.allow_admin_prompt, &mut on_stage)?;
            }
            Err(err) => {
                return Err(MoveError::Failed(format!(
                    "failed to copy bundle to {}: {err}",
                    dest.display()
                )));
            }
        }
    } else {
        run_admin_fallback(ctx, &dest, config.allow_admin_prompt, &mut on_stage)?;
    }

    on_stage(MoveStage::Relaunching);
    relaunch_moved_bundle(&dest, &config.launch_args)?;

    if let Some(mount) = ctx.origin.dmg_mount_point() {
        schedule_dmg_eject(mount, std::process::id());
    }

    Ok(dest)
}

fn run_admin_fallback(
    ctx: &MoveContext,
    dest: &Path,
    allow_admin: bool,
    on_stage: &mut impl FnMut(MoveStage),
) -> Result<(), MoveError> {
    if !allow_admin {
        return Err(MoveError::Failed(format!(
            "{} is not writable and administrator prompt is disabled",
            ctx.target_dir.display()
        )));
    }
    on_stage(MoveStage::RequestingAdmin);
    run_privileged_move(&ctx.source_bundle, dest)
}

pub fn is_target_writable(target_dir: &Path, dest: &Path) -> bool {
    let probe = target_dir.join(format!(".scd-write-probe-{}", std::process::id()));
    if fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&probe)
        .is_err()
    {
        return false;
    }
    let _ = fs::remove_file(&probe);
    if dest.exists() {
        let sub = dest.join(format!(".scd-write-probe-{}", std::process::id()));
        if fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&sub)
            .is_err()
        {
            return false;
        }
        let _ = fs::remove_file(&sub);
    }
    true
}

fn install_bundle_unprivileged(source: &Path, target_dir: &Path, dest: &Path) -> io::Result<()> {
    let staging_dir = tempfile::Builder::new()
        .prefix(".scd-move-stage-")
        .tempdir_in(target_dir)?;
    let staged = staging_dir.path().join(
        dest.file_name()
            .unwrap_or_else(|| std::ffi::OsStr::new(MAC_BUNDLE_NAME)),
    );
    let status = Command::new("/usr/bin/ditto")
        .arg(source)
        .arg(&staged)
        .status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "ditto failed with exit code {:?}",
            status.code()
        )));
    }
    let _ = Command::new("/usr/bin/xattr")
        .args(["-dr", "com.apple.quarantine"])
        .arg(&staged)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    if dest.exists() {
        match swap_paths(&staged, dest) {
            Ok(()) => {}
            Err(err) if err.kind() == io::ErrorKind::PermissionDenied => return Err(err),
            Err(_) => {
                let backup_dir = tempfile::Builder::new()
                    .prefix(".scd-move-backup-")
                    .tempdir_in(target_dir)?;
                let backup = backup_dir.path().join("previous.app");
                fs::rename(dest, &backup)?;
                if let Err(err) = fs::rename(&staged, dest) {
                    let _ = fs::rename(&backup, dest);
                    return Err(err);
                }
            }
        }
    } else {
        fs::rename(&staged, dest)?;
    }
    let _ = Command::new("/usr/bin/touch").arg(dest).status();
    Ok(())
}

fn swap_paths(staged: &Path, target: &Path) -> io::Result<()> {
    let from = CString::new(staged.as_os_str().as_bytes())?;
    let to = CString::new(target.as_os_str().as_bytes())?;
    let res = unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_SWAP) };
    if res == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

pub fn list_dmg_mount_points() -> Vec<PathBuf> {
    let Ok(out) = Command::new("/usr/bin/hdiutil").arg("info").output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    parse_hdiutil_mount_points(&String::from_utf8_lossy(&out.stdout))
}
