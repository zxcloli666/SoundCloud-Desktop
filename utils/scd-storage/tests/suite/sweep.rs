use crate::common;

use std::fs;

use common::{create_roots, write};
use sc_cache::Roots;
use scd_storage::config::{self, LocationConfig};
use scd_storage::{StorageLocation, prepare_target, remove_cache_files, rescue_saved};
use tempfile::TempDir;

#[test]
fn cleanup_keeps_foreign_files() {
    let tmp = TempDir::new().unwrap();
    let dirs = create_roots(tmp.path());
    write(&dirs.audio.join("soundcloud_tracks_2.audio"), b"plain");
    write(
        &dirs.incoming.join("soundcloud_tracks_3.audio.part"),
        b"partial",
    );
    write(&dirs.liked.join("keep.txt"), b"mine");

    remove_cache_files(&dirs);

    assert!(!dirs.audio.exists());
    assert!(!dirs.incoming.exists());
    assert!(dirs.liked.join("keep.txt").is_file());
}

#[test]
fn rescue_moves_only_missing_saved_tracks() {
    let tmp = TempDir::new().unwrap();
    let from = create_roots(&tmp.path().join("fallback"));
    let to = create_roots(&tmp.path().join("drive"));
    write(
        &from.liked.join("soundcloud_tracks_1.audio"),
        b"saved-offline",
    );
    write(&from.liked.join("soundcloud_tracks_2.audio"), b"older");
    write(&to.liked.join("soundcloud_tracks_2.audio"), b"newer");
    write(&from.audio.join("soundcloud_tracks_3.audio"), b"played");

    let outcome = rescue_saved(&from, &to);
    assert!(outcome.rescued_all);
    assert!(outcome.rescued_any);
    assert_eq!(
        fs::read(to.liked.join("soundcloud_tracks_1.audio")).unwrap(),
        b"saved-offline"
    );
    assert_eq!(
        fs::read(to.liked.join("soundcloud_tracks_2.audio")).unwrap(),
        b"newer"
    );
    assert!(!to.audio.join("soundcloud_tracks_3.audio").exists());
    assert!(!from.liked.join("soundcloud_tracks_1.audio").exists());
}

#[test]
fn failed_rescue_keeps_saved_tracks_at_the_source() {
    let tmp = TempDir::new().unwrap();
    let from = create_roots(&tmp.path().join("fallback"));
    fs::create_dir_all(tmp.path().join("drive")).unwrap();
    let to = Roots::under(&tmp.path().join("drive"));
    write(&to.liked, b"not a folder");
    write(&from.liked.join("soundcloud_tracks_1.audio"), b"saved");

    let outcome = rescue_saved(&from, &to);
    assert!(!outcome.rescued_all);
    assert!(!outcome.rescued_any);
    assert_eq!(
        fs::read(from.liked.join("soundcloud_tracks_1.audio")).unwrap(),
        b"saved"
    );
}

#[test]
fn fallback_root_is_cleaned_once_the_drive_returns() {
    let tmp = TempDir::new().unwrap();
    let default_root = tmp.path().join("default");
    let data_dir = tmp.path().join("data");
    let drive = tmp.path().join("drive");
    let config_path = config::config_path(&data_dir);
    config::save(
        &config_path,
        &LocationConfig {
            audio_root: Some(drive.clone()),
            ..Default::default()
        },
    )
    .unwrap();

    let offline = StorageLocation::init(&default_root, &data_dir);
    assert!(offline.is_unavailable());
    let fallback = offline.roots();
    write(&fallback.audio.join("soundcloud_tracks_1.audio"), b"played");
    write(&fallback.liked.join("soundcloud_tracks_2.audio"), b"saved");
    assert!(!offline.sweep_stale_roots());
    assert!(fallback.audio.join("soundcloud_tracks_1.audio").is_file());

    fs::create_dir_all(&drive).unwrap();
    let back = StorageLocation::init(&default_root, &data_dir);
    assert!(!back.is_unavailable());
    assert!(back.sweep_stale_roots());

    assert!(!fallback.audio.exists());
    assert!(
        back.roots()
            .liked
            .join("soundcloud_tracks_2.audio")
            .is_file()
    );
    let cfg = config::load(&config_path);
    assert!(cfg.stale_roots.is_empty());
    assert!(cfg.fallback_roots.is_empty());
}

#[test]
fn fallback_root_keeps_saved_tracks_until_they_reach_the_drive() {
    let tmp = TempDir::new().unwrap();
    let default_root = tmp.path().join("default");
    let data_dir = tmp.path().join("data");
    let drive = tmp.path().join("drive");
    let config_path = config::config_path(&data_dir);
    config::save(
        &config_path,
        &LocationConfig {
            audio_root: Some(drive.clone()),
            ..Default::default()
        },
    )
    .unwrap();

    let fallback = StorageLocation::init(&default_root, &data_dir).roots();
    write(&fallback.audio.join("soundcloud_tracks_1.audio"), b"played");
    write(&fallback.liked.join("soundcloud_tracks_2.audio"), b"saved");

    fs::create_dir_all(&drive).unwrap();
    let back = StorageLocation::init(&default_root, &data_dir);
    let target_liked = back.roots().liked;
    fs::remove_dir(&target_liked).unwrap();
    write(&target_liked, b"not a folder");
    assert!(!back.sweep_stale_roots());

    assert!(!fallback.audio.exists());
    assert_eq!(
        fs::read(fallback.liked.join("soundcloud_tracks_2.audio")).unwrap(),
        b"saved"
    );
    assert_eq!(
        config::load(&config_path).fallback_roots,
        vec![default_root]
    );
}

#[test]
fn starting_empty_still_carries_saved_tracks_over() {
    let tmp = TempDir::new().unwrap();
    let default_root = tmp.path().join("default");
    let data_dir = tmp.path().join("data");
    let drive = tmp.path().join("drive");
    let first = StorageLocation::init(&default_root, &data_dir);
    let old = first.roots();
    write(&old.liked.join("soundcloud_tracks_1.audio"), b"saved");
    write(&old.audio.join("soundcloud_tracks_2.audio"), b"played");
    prepare_target(&drive).unwrap();
    first.commit(&drive).unwrap();
    write(
        &old.liked.join("soundcloud_tracks_3.audio"),
        b"saved after commit",
    );

    let moved = StorageLocation::init(&default_root, &data_dir);
    assert!(moved.sweep_stale_roots());

    let liked = moved.roots().liked;
    assert!(!old.liked.exists());
    assert!(!old.audio.exists());
    assert_eq!(
        fs::read(liked.join("soundcloud_tracks_1.audio")).unwrap(),
        b"saved"
    );
    assert_eq!(
        fs::read(liked.join("soundcloud_tracks_3.audio")).unwrap(),
        b"saved after commit"
    );
    assert!(
        !moved
            .roots()
            .audio
            .join("soundcloud_tracks_2.audio")
            .exists()
    );
    assert!(
        config::load(&config::config_path(&data_dir))
            .stale_roots
            .is_empty()
    );
}
