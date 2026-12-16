use crate::common;

use std::fs;
use std::time::{Duration, Instant};

use common::Rig;
use sc_app::Change;
use scd_storage::{PROGRESS_EVENT, ROOT_FOLDER, SLICE_KEY, StorageLocationInfo};
use serde_json::{Value, json};
use tempfile::TempDir;

const DEADLINE: Duration = Duration::from_secs(30);

#[tokio::test]
async fn hidden_relocation_skips_publishes_and_syncs_once_on_show() {
    let target_dir = TempDir::new().unwrap();
    let picked = target_dir.path().to_path_buf();
    let rig = Rig::start(vec![picked.clone()], |_, cache_dir| {
        let audio = cache_dir.join("audio");
        fs::create_dir_all(&audio).unwrap();
        for i in 0..32 {
            fs::write(
                audio.join(format!("soundcloud_tracks_{i}.audio")),
                vec![b'a'; 1024],
            )
            .unwrap();
        }
    });

    rig.app.set_surface("main", false);
    assert!(!rig.app.drawing());
    let mut bus = rig.app.store().bus().subscribe();

    let moved = rig
        .app
        .dispatch(
            "storage.relocate",
            json!({ "target": picked.display().to_string(), "moveFiles": true }),
        )
        .await
        .unwrap();
    let expected = picked.join(ROOT_FOLDER).display().to_string();
    assert_eq!(moved, Value::String(expected.clone()));

    let mut hidden_publishes = 0usize;
    while let Ok(change) = bus.try_recv() {
        match change {
            Change::Slice(s) if &*s.key == SLICE_KEY => hidden_publishes += 1,
            Change::Event(ev) if &*ev.name == PROGRESS_EVENT => hidden_publishes += 1,
            _ => {}
        }
    }
    assert_eq!(hidden_publishes, 0);

    rig.app.set_surface("main", true);
    let deadline = Instant::now() + DEADLINE;
    let mut shown = Vec::new();
    while Instant::now() < deadline {
        while let Ok(change) = bus.try_recv() {
            if let Change::Slice(s) = change
                && &*s.key == SLICE_KEY
            {
                let info: StorageLocationInfo = serde_json::from_value((*s.value).clone()).unwrap();
                shown.push(info);
            }
        }
        if !shown.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(shown.len(), 1);
    assert!(!shown[0].relocating);
    assert_eq!(shown[0].pending_path.as_deref(), Some(expected.as_str()));
}
