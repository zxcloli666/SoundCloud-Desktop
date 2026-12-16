use crate::common;

use std::fs;
use std::future::Future;
use std::task::{Context, Waker};
use std::time::{Duration, Instant};

use common::Rig;
use sc_app::{Change, PickKind};
use scd_opener::OpenAction;
use scd_storage::config::{self, LocationConfig};
use scd_storage::{
    PROGRESS_EVENT, ROOT_FOLDER, SLICE_KEY, StorageLocation, StorageLocationInfo,
    StoragePickResult, StorageRelocateProgress,
};
use serde_json::{Value, json};
use tempfile::TempDir;

const DEADLINE: Duration = Duration::from_secs(30);

#[tokio::test]
async fn relocate_updates_slice_emits_progress_persists_and_can_be_undone() {
    let target_dir = TempDir::new().unwrap();
    let picked = target_dir.path().to_path_buf();
    let rig = Rig::start(vec![picked.clone()], |_, cache_dir| {
        let liked = cache_dir.join("audio_liked");
        let audio = cache_dir.join("audio");
        fs::create_dir_all(&liked).unwrap();
        fs::create_dir_all(&audio).unwrap();
        fs::write(liked.join("soundcloud_tracks_1.audio"), b"liked-audio").unwrap();
        fs::write(
            liked.join("soundcloud_tracks_1.audio.meta.json"),
            br#"{"liked":true}"#,
        )
        .unwrap();
        fs::write(audio.join("notes.txt"), b"ignore").unwrap();
    });

    let pick_raw = rig
        .app
        .dispatch("storage.pick_folder", json!({ "title": "Choose folder" }))
        .await
        .unwrap();
    let pick: StoragePickResult = serde_json::from_value(pick_raw).unwrap();
    let expected_target = picked.join(ROOT_FOLDER);
    assert_eq!(pick.picked, picked.display().to_string());
    assert_eq!(pick.target_path, expected_target.display().to_string());
    let specs = rig.picker.specs();
    assert_eq!(specs.len(), 1);
    assert_eq!(specs[0].kind, PickKind::Folder);
    assert_eq!(specs[0].directory, Some(rig.cache_dir.clone()));

    let mut bus = rig.app.store().bus().subscribe();
    let moved = rig
        .app
        .dispatch(
            "storage.relocate",
            json!({ "target": pick.picked, "moveFiles": true }),
        )
        .await
        .unwrap();
    assert_eq!(moved, Value::String(expected_target.display().to_string()));

    let mut progress_events = Vec::new();
    let mut saw_relocating = false;
    let mut last_slice: Option<StorageLocationInfo> = None;
    while let Ok(change) = bus.try_recv() {
        match change {
            Change::Event(ev) if &*ev.name == PROGRESS_EVENT => {
                let p: StorageRelocateProgress =
                    serde_json::from_value(ev.payload.as_ref().clone()).unwrap();
                progress_events.push(p);
            }
            Change::Slice(slice) if &*slice.key == SLICE_KEY => {
                let info: StorageLocationInfo =
                    serde_json::from_value(slice.value.as_ref().clone()).unwrap();
                if info.relocating {
                    saw_relocating = true;
                }
                last_slice = Some(info);
            }
            _ => {}
        }
    }
    assert!(saw_relocating);
    assert!(!progress_events.is_empty());
    let final_progress = progress_events.last().unwrap();
    assert_eq!(final_progress.files, 2);
    assert_eq!(final_progress.total_files, 2);
    assert_eq!(final_progress.bytes, final_progress.total_bytes);

    let final_slice = last_slice.unwrap();
    assert!(!final_slice.relocating);
    assert_eq!(final_slice.progress, None);
    assert_eq!(
        final_slice.pending_path.as_deref(),
        Some(expected_target.to_str().unwrap())
    );
    let info: StorageLocationInfo =
        serde_json::from_value(rig.app.dispatch("storage.info", Value::Null).await.unwrap())
            .unwrap();
    assert_eq!(info, final_slice);

    let cfg = config::load(&config::config_path(&rig.data_dir));
    assert_eq!(cfg.audio_root, Some(expected_target.clone()));
    assert_eq!(cfg.stale_roots, vec![rig.cache_dir.clone()]);

    let rebooted = StorageLocation::init(&rig.cache_dir, &rig.data_dir);
    assert_eq!(rebooted.active_root(), expected_target.as_path());
    assert!(!rebooted.is_unavailable());
    assert!(
        expected_target
            .join("audio_liked/soundcloud_tracks_1.audio")
            .is_file()
    );
    assert!(!expected_target.join("audio/notes.txt").exists());

    let undone = rig
        .app
        .dispatch(
            "storage.relocate",
            json!({ "target": null, "moveFiles": false }),
        )
        .await
        .unwrap();
    assert_eq!(undone, Value::String(rig.cache_dir.display().to_string()));
    assert_eq!(rig.handle.info().pending_path, None);
    let cfg_after_undo = config::load(&config::config_path(&rig.data_dir));
    assert_eq!(cfg_after_undo.audio_root, None);
    assert_eq!(cfg_after_undo.stale_roots, vec![expected_target]);
}

#[tokio::test]
async fn forget_unavailable_drive_commits_default_without_same_error() {
    let missing_holder = TempDir::new().unwrap();
    let missing = missing_holder.path().join("offline").join(ROOT_FOLDER);
    let missing_clone = missing.clone();
    let rig = Rig::start(Vec::new(), move |data_dir, _| {
        config::save(
            &config::config_path(data_dir),
            &LocationConfig {
                audio_root: Some(missing_clone),
                ..Default::default()
            },
        )
        .unwrap();
    });

    let before = rig.handle.info();
    assert!(before.is_default);
    assert_eq!(
        before.unavailable_path.as_deref(),
        Some(missing.to_str().unwrap())
    );

    let res = rig
        .app
        .dispatch(
            "storage.relocate",
            json!({ "target": null, "moveFiles": false }),
        )
        .await
        .unwrap();
    assert_eq!(res, Value::String(rig.cache_dir.display().to_string()));

    let after = rig.handle.info();
    assert_eq!(after.unavailable_path, None);
    assert_eq!(after.pending_path, None);
    let cfg = config::load(&config::config_path(&rig.data_dir));
    assert_eq!(cfg.audio_root, None);
    assert!(cfg.fallback_roots.is_empty());
    assert!(cfg.stale_roots.is_empty());
}

#[tokio::test]
async fn dropped_relocate_future_clears_busy_flag() {
    let target_dir = TempDir::new().unwrap();
    let rig = Rig::start(Vec::new(), |_, cache_dir| {
        let audio = cache_dir.join("audio");
        fs::create_dir_all(&audio).unwrap();
        let payload = vec![b'x'; 64 * 1024];
        for i in 0..24 {
            fs::write(audio.join(format!("soundcloud_tracks_{i}.audio")), &payload).unwrap();
        }
    });

    let mut fut = Box::pin(rig.app.dispatch(
        "storage.relocate",
        json!({ "target": target_dir.path(), "moveFiles": true }),
    ));
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let _ = fut.as_mut().poll(&mut cx);
    drop(fut);

    let start = Instant::now();
    while rig.handle.info().relocating {
        assert!(start.elapsed() < DEADLINE, "relocating flag stayed stuck");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let reset = rig
        .app
        .dispatch(
            "storage.relocate",
            json!({ "target": null, "moveFiles": false }),
        )
        .await;
    assert!(reset.is_ok(), "subsequent relocate returned {reset:?}");
}

#[tokio::test]
async fn open_folder_opens_relocated_root_outside_cache_dir() {
    let custom_dir = TempDir::new().unwrap();
    let custom_root = custom_dir.path().join(ROOT_FOLDER);
    fs::create_dir_all(&custom_root).unwrap();
    let custom_clone = custom_root.clone();
    let rig = Rig::start(Vec::new(), move |data_dir, _| {
        config::save(
            &config::config_path(data_dir),
            &LocationConfig {
                audio_root: Some(custom_clone),
                ..Default::default()
            },
        )
        .unwrap();
    });

    let out = rig
        .app
        .dispatch("storage.open_folder", Value::Null)
        .await
        .unwrap();
    assert_eq!(out, Value::Null);
    let actions = rig.opened.lock().unwrap().clone();
    assert_eq!(
        actions,
        vec![OpenAction::OpenDir(fs::canonicalize(&custom_root).unwrap())]
    );
}
