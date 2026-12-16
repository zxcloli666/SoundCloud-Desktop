use crate::common;

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use common::{create_roots, write};
use scd_storage::config::{self, LocationConfig};
use scd_storage::{
    ROOT_FOLDER, RelocateError, StorageRelocateProgress, copy_cache, prepare_target, root_for_pick,
    validate_target,
};
use tempfile::TempDir;

#[test]
fn picked_folder_gets_its_own_subfolder_once() {
    let picked = Path::new("/mnt/music");
    assert_eq!(root_for_pick(picked), picked.join(ROOT_FOLDER));
    let again = picked.join(ROOT_FOLDER);
    assert_eq!(root_for_pick(&again), again);
}

#[test]
fn rejects_same_nested_including_subfolders_and_missing_targets() {
    let tmp = TempDir::new().unwrap();
    let active = tmp.path().join("active");
    create_roots(&active);
    let sub = active.join("sub");
    fs::create_dir_all(&sub).unwrap();

    assert_eq!(validate_target(&active, &active), Err(RelocateError::Same));
    assert_eq!(
        validate_target(&active, &active.join("audio_liked").join(ROOT_FOLDER)),
        Err(RelocateError::Nested)
    );
    assert_eq!(
        validate_target(&active, &sub.join(ROOT_FOLDER)),
        Err(RelocateError::Nested)
    );
    assert_eq!(
        validate_target(&active, tmp.path()),
        Err(RelocateError::Nested)
    );
    assert_eq!(
        validate_target(&active, &tmp.path().join("gone").join(ROOT_FOLDER)),
        Err(RelocateError::Missing)
    );
    assert_eq!(
        validate_target(&active, Path::new("relative/SoundCloud Desktop")),
        Err(RelocateError::Missing)
    );
    assert_eq!(
        validate_target(&active, &tmp.path().join(ROOT_FOLDER)),
        Ok(())
    );
}

#[test]
fn copies_only_cache_files_and_keeps_their_play_time() {
    let tmp = TempDir::new().unwrap();
    let from = create_roots(&tmp.path().join("from"));
    let liked = from.liked.join("soundcloud_tracks_1.audio");
    write(&liked, b"liked-bytes");
    write(
        &from.liked.join("soundcloud_tracks_1.audio.meta.json"),
        b"{}",
    );
    write(&from.audio.join("soundcloud_tracks_2.audio"), b"plain");
    write(
        &from.incoming.join("soundcloud_tracks_3.audio.part"),
        b"partial",
    );
    write(&from.audio.join("notes.txt"), b"foreign");
    let played = SystemTime::now() - Duration::from_secs(86_400);
    fs::File::options()
        .write(true)
        .open(&liked)
        .unwrap()
        .set_times(
            fs::FileTimes::new()
                .set_accessed(played)
                .set_modified(played),
        )
        .unwrap();

    let to = prepare_target(&tmp.path().join("to")).unwrap();
    let mut last = StorageRelocateProgress::default();
    copy_cache(&from, &to, |p| last = p).unwrap();

    assert_eq!(last.total_files, 3);
    assert_eq!(last.files, 3);
    assert_eq!(last.bytes, last.total_bytes);
    assert_eq!(
        fs::read(to.liked.join("soundcloud_tracks_1.audio")).unwrap(),
        b"liked-bytes"
    );
    assert!(
        to.liked
            .join("soundcloud_tracks_1.audio.meta.json")
            .is_file()
    );
    assert!(to.audio.join("soundcloud_tracks_2.audio").is_file());
    assert!(!to.incoming.join("soundcloud_tracks_3.audio.part").exists());
    assert!(!to.audio.join("notes.txt").exists());
    let copied = fs::metadata(to.liked.join("soundcloud_tracks_1.audio")).unwrap();
    assert_eq!(copied.modified().unwrap(), played);
}

#[test]
fn copies_equal_length_modified_meta_json() {
    let tmp = TempDir::new().unwrap();
    let from = create_roots(&tmp.path().join("from"));
    let to = prepare_target(&tmp.path().join("to")).unwrap();
    let src_meta = from.liked.join("soundcloud_tracks_9.audio.meta.json");
    let dst_meta = to.liked.join("soundcloud_tracks_9.audio.meta.json");
    let stamp = SystemTime::now() - Duration::from_secs(60);
    let sq = br#"{"quality":"sq"}"#;
    let hq = br#"{"quality":"hq"}"#;
    assert_eq!(sq.len(), hq.len());
    write(&src_meta, hq);
    write(&dst_meta, sq);
    for path in [&src_meta, &dst_meta] {
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(stamp))
            .unwrap();
    }

    copy_cache(&from, &to, |_| {}).unwrap();
    assert_eq!(fs::read(&dst_meta).unwrap(), hq);
}

#[test]
fn rollback_removes_only_newly_created_files() {
    let tmp = TempDir::new().unwrap();
    let from = create_roots(&tmp.path().join("from"));
    let to = prepare_target(&tmp.path().join("to")).unwrap();

    write(&to.audio.join("soundcloud_tracks_0.audio"), b"existing-v1");
    write(
        &from.audio.join("soundcloud_tracks_0.audio"),
        b"existing-v2-longer",
    );
    write(
        &from.audio.join("soundcloud_tracks_1.audio"),
        b"newly-added",
    );
    write(&from.liked.join("soundcloud_tracks_2.audio"), b"will-fail");
    let blocking_dir = to.liked.join("soundcloud_tracks_2.audio");
    fs::create_dir_all(&blocking_dir).unwrap();
    write(&blocking_dir.join("keep"), b"non-empty");

    let err = copy_cache(&from, &to, |_| {}).unwrap_err();
    assert_ne!(err, RelocateError::Busy);
    assert!(!to.audio.join("soundcloud_tracks_1.audio").exists());
    assert!(to.audio.join("soundcloud_tracks_0.audio").is_file());
    assert!(!to.liked.join("soundcloud_tracks_2.audio.part").exists());
}

#[test]
fn config_save_leaves_no_temp_files() {
    let tmp = TempDir::new().unwrap();
    let path = config::config_path(tmp.path());
    for i in 0..8 {
        let cfg = LocationConfig {
            audio_root: Some(tmp.path().join(format!("root-{i}"))),
            stale_roots: vec![tmp.path().join("stale")],
            fallback_roots: Vec::new(),
        };
        config::save(&path, &cfg).unwrap();
    }
    let loaded = config::load(&path);
    assert_eq!(loaded.audio_root, Some(tmp.path().join("root-7")));
    let entries: Vec<String> = fs::read_dir(tmp.path())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(entries, vec![scd_storage::CONFIG_FILE.to_owned()]);
}

#[test]
fn detects_linux_document_portal_paths() {
    assert!(scd_storage::target::is_portal_path_linux(Path::new(
        "/run/user/1000/doc/ab12cd/Music/SoundCloud Desktop"
    )));
    assert!(!scd_storage::target::is_portal_path_linux(Path::new(
        "/run/user/1000/Music/SoundCloud Desktop"
    )));
    assert!(!scd_storage::target::is_portal_path_linux(Path::new(
        "run/user/1000/doc/ab12cd"
    )));
}

#[cfg(target_os = "linux")]
#[test]
fn rejects_document_portal_targets() {
    let tmp = TempDir::new().unwrap();
    let active = tmp.path().join("active");
    assert_eq!(
        validate_target(
            &active,
            Path::new("/run/user/1000/doc/ab12cd/Music/SoundCloud Desktop")
        ),
        Err(RelocateError::Sandboxed)
    );
}
