use std::ffi::CString;
use std::fs::{self, File};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

use flate2::read::GzDecoder;
use tempfile::TempDir;

const SWAP_BUNDLE_JXA: &str = r#"function run(argv) {
  ObjC.import("stdio");
  return $.renamex_np(argv[0], argv[1], 2) === 0 ? "swapped" : "failed";
}"#;

pub(crate) fn install(archive: &Path, bundle: &Path) -> io::Result<()> {
    let app_dev = fs::symlink_metadata(bundle)?.dev();
    let tmp_root = [
        Some(std::env::temp_dir()),
        bundle.parent().map(Path::to_path_buf),
    ]
    .into_iter()
    .flatten()
    .find(|dir| dir.metadata().is_ok_and(|meta| meta.dev() == app_dev))
    .ok_or_else(|| io::Error::other("no temp dir on the app volume"))?;
    let backup_dir = tempfile::Builder::new()
        .prefix("update-current-")
        .tempdir_in(&tmp_root)?;
    let extract_dir = tempfile::Builder::new()
        .prefix("update-new-")
        .tempdir_in(&tmp_root)?;
    let staged = unpack(archive, extract_dir.path())?;
    fs::set_permissions(&staged, fs::Permissions::from_mode(0o755))?;
    let backup = backup_dir.path().join("current_app");
    let moved = match swap_bundle(bundle, &staged) {
        Err(error) if error.kind() != io::ErrorKind::PermissionDenied => {
            tracing::debug!(%error, "cannot swap the app bundles, moving them instead");
            replace_bundle(bundle, &staged, &backup)
        }
        other => other,
    };
    match moved {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            privileged(bundle, &staged, &backup)
                .map_err(|error| restore_or(bundle, backup_dir, &backup, error))?;
        }
        Err(error) => return Err(restore_or(bundle, backup_dir, &backup, error)),
    }
    let _ = Command::new("touch").arg(bundle).status();
    Ok(())
}

fn unpack(archive: &Path, into: &Path) -> io::Result<PathBuf> {
    tar::Archive::new(GzDecoder::new(File::open(archive)?)).unpack(into)?;
    let mut found = fs::read_dir(into)?.flatten().map(|entry| entry.path());
    match (found.next(), found.next()) {
        (Some(app), None) if fs::symlink_metadata(&app).is_ok_and(|meta| meta.is_dir()) => Ok(app),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the update is not one app bundle",
        )),
    }
}

fn swap_bundle(target: &Path, staged: &Path) -> io::Result<()> {
    let from = CString::new(staged.as_os_str().as_bytes())?;
    let to = CString::new(target.as_os_str().as_bytes())?;
    let result = unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_SWAP) };
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

pub(crate) fn replace_bundle(target: &Path, staged: &Path, backup: &Path) -> io::Result<()> {
    fs::rename(target, backup)?;
    if let Err(error) = fs::rename(staged, target) {
        let _ = fs::rename(backup, target);
        return Err(error);
    }
    Ok(())
}

fn privileged(target: &Path, staged: &Path, backup: &Path) -> io::Result<()> {
    let script = format!(
        "do shell script {} with administrator privileges",
        applescript_string(&privileged_command(target, staged, backup))
    );
    let status = Command::new("/usr/bin/osascript")
        .arg("-e")
        .arg(script)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "failed to move the new app into place",
        ))
    }
}

pub(crate) fn privileged_command(target: &Path, staged: &Path, backup: &Path) -> String {
    let swap = sh_quote(Path::new(SWAP_BUNDLE_JXA));
    let target = sh_quote(target);
    let staged = sh_quote(staged);
    let backup = sh_quote(backup);
    format!(
        "case \"$(/usr/bin/osascript -l JavaScript -e {swap} {staged} {target} 2>/dev/null)\" in swapped) rm -rf {staged};; failed) mv -f {target} {backup} && {{ mv -f {staged} {target} || {{ mv -f {backup} {target}; exit 1; }}; }} && rm -rf {backup};; *) exit 1;; esac"
    )
}

fn sh_quote(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', r"'\''"))
}

pub(crate) fn applescript_string(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', r"\\").replace('"', "\\\""))
}

fn restore_or(target: &Path, backup_dir: TempDir, backup: &Path, error: io::Error) -> io::Error {
    match keep_backup(target, backup_dir, backup, std::env::home_dir().as_deref()) {
        Some(kept) => io::Error::other(format!(
            "{error}; the previous app was not restored and is kept at {}",
            kept.display()
        )),
        None => error,
    }
}

pub(crate) fn keep_backup(
    target: &Path,
    backup_dir: TempDir,
    backup: &Path,
    fallback_dir: Option<&Path>,
) -> Option<PathBuf> {
    if fs::symlink_metadata(target).is_ok() || fs::symlink_metadata(backup).is_err() {
        return None;
    }
    let mut name = target.file_stem().unwrap_or_default().to_os_string();
    name.push(" (previous version)");
    if let Some(extension) = target.extension() {
        name.push(".");
        name.push(extension);
    }
    let kept = [target.parent(), fallback_dir]
        .into_iter()
        .flatten()
        .map(|dir| dir.join(&name))
        .filter(|kept| fs::symlink_metadata(kept).is_err())
        .find(|kept| fs::rename(backup, kept).is_ok());
    match kept {
        Some(kept) => Some(kept),
        None => {
            let _ = backup_dir.keep();
            Some(backup.to_path_buf())
        }
    }
}
