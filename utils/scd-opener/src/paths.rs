use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::OpenerError;

pub(crate) fn resolve_existing(path: &Path) -> Result<PathBuf, OpenerError> {
    if path.as_os_str().is_empty() {
        return Err(OpenerError::NotFound("path is empty".to_owned()));
    }
    if !path.is_absolute() {
        return Err(OpenerError::OutsideRoots(format!(
            "path must be absolute: {}",
            path.display()
        )));
    }
    fs::canonicalize(path).map_err(|err| match err.kind() {
        ErrorKind::NotFound => OpenerError::NotFound(format!("path not found: {}", path.display())),
        _ => OpenerError::Launch(format!("cannot resolve path {}: {err}", path.display())),
    })
}

pub(crate) fn resolve_in_roots(path: &Path, roots: &[PathBuf]) -> Result<PathBuf, OpenerError> {
    if path.as_os_str().is_empty() {
        return Err(OpenerError::NotFound("path is empty".to_owned()));
    }
    if !path.is_absolute() {
        return Err(OpenerError::OutsideRoots(format!(
            "path must be absolute: {}",
            path.display()
        )));
    }
    let canonical = fs::canonicalize(path).map_err(|err| match err.kind() {
        ErrorKind::NotFound => OpenerError::NotFound(format!("path not found: {}", path.display())),
        _ => OpenerError::OutsideRoots(format!("cannot resolve path {}: {err}", path.display())),
    })?;
    for root in roots {
        let Ok(canon_root) = fs::canonicalize(root) else {
            continue;
        };
        if canonical.starts_with(&canon_root) {
            return Ok(canonical);
        }
    }
    Err(OpenerError::OutsideRoots(format!(
        "path is outside allowed roots: {}",
        path.display()
    )))
}

pub(crate) fn resolve_dir_in_roots(path: &Path, roots: &[PathBuf]) -> Result<PathBuf, OpenerError> {
    let canonical = resolve_in_roots(path, roots)?;
    if !canonical.is_dir() {
        return Err(OpenerError::NotDir(format!(
            "not a directory: {}",
            path.display()
        )));
    }
    Ok(canonical)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_existing_absolute_path_resolves_anywhere() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("song.flac");
        fs::write(&file, "x").unwrap();
        assert_eq!(
            resolve_existing(&file).unwrap(),
            fs::canonicalize(&file).unwrap()
        );
        assert!(matches!(
            resolve_existing(&dir.path().join("gone.flac")),
            Err(OpenerError::NotFound(_))
        ));
        assert!(matches!(
            resolve_existing(Path::new("song.flac")),
            Err(OpenerError::OutsideRoots(_))
        ));
    }

    #[test]
    fn allows_files_and_dirs_inside_roots() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let logs = dir.path().join("logs");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&logs).unwrap();
        let log_file = logs.join("desktop.log");
        fs::write(&log_file, "ok").unwrap();

        let roots = vec![data.clone(), logs.clone()];
        assert_eq!(
            resolve_in_roots(&log_file, &roots).unwrap(),
            fs::canonicalize(&log_file).unwrap()
        );
        assert_eq!(
            resolve_dir_in_roots(&data, &roots).unwrap(),
            fs::canonicalize(&data).unwrap()
        );
        assert!(matches!(
            resolve_dir_in_roots(&log_file, &roots),
            Err(OpenerError::NotDir(_))
        ));
    }

    #[test]
    fn refuses_outside_paths_dotdot_prefix_siblings_and_relative() {
        let dir = tempfile::tempdir().unwrap();
        let allowed = dir.path().join("app");
        let sibling = dir.path().join("app-evil");
        let outside_dir = dir.path().join("outside");
        fs::create_dir_all(&allowed).unwrap();
        fs::create_dir_all(&sibling).unwrap();
        fs::create_dir_all(&outside_dir).unwrap();
        let sibling_file = sibling.join("secret.txt");
        let outside_file = outside_dir.join("secret.txt");
        fs::write(&sibling_file, "no").unwrap();
        fs::write(&outside_file, "no").unwrap();

        let roots = vec![allowed.clone()];
        assert!(matches!(
            resolve_in_roots(&outside_file, &roots),
            Err(OpenerError::OutsideRoots(_))
        ));
        assert!(matches!(
            resolve_in_roots(&sibling_file, &roots),
            Err(OpenerError::OutsideRoots(_))
        ));
        let traversal = allowed.join("..").join("outside").join("secret.txt");
        assert!(matches!(
            resolve_in_roots(&traversal, &roots),
            Err(OpenerError::OutsideRoots(_))
        ));
        assert!(matches!(
            resolve_in_roots(Path::new("relative.txt"), &roots),
            Err(OpenerError::OutsideRoots(_))
        ));
        assert!(matches!(
            resolve_in_roots(Path::new(""), &roots),
            Err(OpenerError::NotFound(_))
        ));
        assert!(matches!(
            resolve_in_roots(&allowed.join("missing.log"), &roots),
            Err(OpenerError::NotFound(_))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn refuses_symlinks_escaping_roots() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().unwrap();
        let allowed = dir.path().join("allowed");
        let outside = dir.path().join("outside");
        fs::create_dir_all(&allowed).unwrap();
        fs::create_dir_all(&outside).unwrap();
        let outside_file = outside.join("secret.txt");
        let inside_file = allowed.join("ok.txt");
        fs::write(&outside_file, "secret").unwrap();
        fs::write(&inside_file, "ok").unwrap();

        let escape_file = allowed.join("escape-file");
        let escape_dir = allowed.join("escape-dir");
        let internal_link = allowed.join("internal-link");
        symlink(&outside_file, &escape_file).unwrap();
        symlink(&outside, &escape_dir).unwrap();
        symlink(&inside_file, &internal_link).unwrap();

        let roots = vec![allowed.clone()];
        assert!(matches!(
            resolve_in_roots(&escape_file, &roots),
            Err(OpenerError::OutsideRoots(_))
        ));
        assert!(matches!(
            resolve_dir_in_roots(&escape_dir, &roots),
            Err(OpenerError::OutsideRoots(_))
        ));
        assert!(matches!(
            resolve_in_roots(&escape_dir.join("secret.txt"), &roots),
            Err(OpenerError::OutsideRoots(_))
        ));
        assert_eq!(
            resolve_in_roots(&internal_link, &roots).unwrap(),
            fs::canonicalize(&inside_file).unwrap()
        );
    }

    #[test]
    fn accepts_root_created_after_config() {
        let dir = tempfile::tempdir().unwrap();
        let late_logs = dir.path().join("logs");
        let roots = vec![late_logs.clone()];
        assert!(matches!(
            resolve_dir_in_roots(&late_logs, &roots),
            Err(OpenerError::NotFound(_))
        ));

        fs::create_dir_all(&late_logs).unwrap();
        let file = late_logs.join("app.log");
        fs::write(&file, "hi").unwrap();
        assert_eq!(
            resolve_in_roots(&file, &roots).unwrap(),
            fs::canonicalize(&file).unwrap()
        );
    }
}
