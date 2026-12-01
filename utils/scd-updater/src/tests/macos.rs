use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::install::macos::{
    applescript_string, install, keep_backup, privileged_command, replace_bundle,
};

fn bundle(root: &Path, body: &str) -> std::path::PathBuf {
    let bundle = root.join("SoundCloud.app");
    fs::create_dir_all(bundle.join("Contents/MacOS")).unwrap();
    fs::write(bundle.join("Contents/MacOS/soundcloud-desktop"), body).unwrap();
    bundle
}

fn archive(root: &Path) -> std::path::PathBuf {
    let path = root.join("update.app.tar.gz");
    let encoder = flate2::write::GzEncoder::new(
        fs::File::create(&path).unwrap(),
        flate2::Compression::fast(),
    );
    let mut tar = tar::Builder::new(encoder);
    let body = b"new";
    let mut header = tar::Header::new_gnu();
    header.set_size(body.len() as u64);
    header.set_mode(0o755);
    header.set_cksum();
    tar.append_data(
        &mut header,
        "SoundCloud.app/Contents/MacOS/soundcloud-desktop",
        &body[..],
    )
    .unwrap();
    tar.into_inner().unwrap().finish().unwrap();
    path
}

#[test]
fn bundle_is_swapped_with_the_unpacked_update() {
    let apps = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let target = bundle(apps.path(), "old");
    let archive = archive(work.path());
    install(&archive, &target).unwrap();
    let exe = target.join("Contents/MacOS/soundcloud-desktop");
    assert_eq!(fs::read_to_string(&exe).unwrap(), "new");
    assert_eq!(
        fs::metadata(&exe).unwrap().permissions().mode() & 0o777,
        0o755
    );
    assert_eq!(fs::read_dir(apps.path()).unwrap().count(), 1);
}

#[test]
fn broken_archive_leaves_the_app_alone() {
    let apps = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let target = bundle(apps.path(), "old");
    let archive = work.path().join("broken.tar.gz");
    fs::write(&archive, b"not gzip").unwrap();
    assert!(install(&archive, &target).is_err());
    assert_eq!(
        fs::read_to_string(target.join("Contents/MacOS/soundcloud-desktop")).unwrap(),
        "old"
    );
}

#[test]
fn replace_moves_the_old_bundle_aside() {
    let root = tempfile::tempdir().unwrap();
    let target = bundle(root.path(), "old");
    let staged = root.path().join("staged");
    fs::create_dir_all(&staged).unwrap();
    fs::write(staged.join("marker"), "new").unwrap();
    let backup = root.path().join("backup");
    replace_bundle(&target, &staged, &backup).unwrap();
    assert_eq!(fs::read_to_string(target.join("marker")).unwrap(), "new");
    assert!(backup.join("Contents/MacOS/soundcloud-desktop").exists());
}

#[test]
fn lost_bundle_keeps_the_backup_next_to_it() {
    let root = tempfile::tempdir().unwrap();
    let backup_dir = tempfile::tempdir_in(root.path()).unwrap();
    let backup = backup_dir.path().join("current_app");
    fs::create_dir_all(&backup).unwrap();
    let target = root.path().join("SoundCloud.app");
    let kept = keep_backup(&target, backup_dir, &backup, None).unwrap();
    assert_eq!(kept, root.path().join("SoundCloud (previous version).app"));
    assert!(kept.is_dir());
}

#[test]
fn privileged_swap_quotes_every_path() {
    let command = privileged_command(
        Path::new("/Applications/Sound Cloud.app"),
        Path::new("/tmp/it's"),
        Path::new("/tmp/backup"),
    );
    assert!(command.contains("'/Applications/Sound Cloud.app'"));
    assert!(command.contains(r"'/tmp/it'\''s'"));
    assert!(command.starts_with("case \"$(/usr/bin/osascript -l JavaScript -e "));
    assert_eq!(applescript_string(r#"a "b" \c"#), r#""a \"b\" \\c""#);
}

#[test]
fn an_archive_that_climbs_out_is_refused() {
    let apps = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let target = bundle(apps.path(), "old");
    let path = work.path().join("climb.tar.gz");
    let encoder = flate2::write::GzEncoder::new(
        fs::File::create(&path).unwrap(),
        flate2::Compression::fast(),
    );
    let mut tar = tar::Builder::new(encoder);
    let body = b"evil";
    let name = b"SoundCloud.app/../../../evil";
    let mut header = tar::Header::new_gnu();
    header.as_gnu_mut().unwrap().name[..name.len()].copy_from_slice(name);
    header.set_size(body.len() as u64);
    header.set_mode(0o644);
    header.set_cksum();
    tar.append(&header, &body[..]).unwrap();
    tar.into_inner().unwrap().finish().unwrap();
    assert!(install(&path, &target).is_err());
    let exe = target.join("Contents/MacOS/soundcloud-desktop");
    assert_eq!(fs::read_to_string(exe).unwrap(), "old");
    assert!(!apps.path().join("evil").exists());
    assert!(!apps.path().parent().unwrap().join("evil").exists());
}
