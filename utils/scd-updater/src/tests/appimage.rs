use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::install;

#[test]
fn appimage_is_swapped_in_place_keeping_its_mode() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("SoundCloud.AppImage");
    let update = dir.path().join("update.part");
    fs::write(&target, b"old").unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o751)).unwrap();
    fs::write(&update, b"\x7FELF new").unwrap();
    install::appimage::install(&update, &target).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"\x7FELF new");
    assert_eq!(
        fs::metadata(&target).unwrap().permissions().mode() & 0o777,
        0o751
    );
    let left: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name())
        .collect();
    assert_eq!(left.len(), 2, "{left:?}");
}

#[test]
fn a_failed_copy_leaves_the_appimage_alone() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("SoundCloud.AppImage");
    fs::write(&target, b"old").unwrap();
    let missing = dir.path().join("gone.part");
    assert!(install::appimage::install(&missing, &target).is_err());
    assert_eq!(fs::read(&target).unwrap(), b"old");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}
