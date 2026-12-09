use std::time::Duration;

use serde_json::json;

use crate::sentinel::{ALIVE_FRESH_MS, parse_sentinel, sentinel_path};
use crate::tests::harness::closed_base;
use crate::tests::parity_rpc_and_persistence::{install_and_activate, mount_at, seeded_server};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn themes_alive_rpc_controls_shutdown_sentinel_clearing() {
    let server = seeded_server().await;
    let dir = tempfile::tempdir().unwrap();
    let sentinel = sentinel_path(dir.path());

    let m1 = mount_at(dir.path(), &server.base, None);
    install_and_activate(&m1).await;
    assert!(sentinel.is_file());
    m1.app
        .dispatch("themes.alive", json!({ "alive": true }))
        .await
        .unwrap();
    m1.themes.shutdown();
    assert!(!sentinel.exists());

    let m2 = mount_at(dir.path(), &server.base, None);
    m2.app
        .dispatch("themes.activate", json!({ "id": "midnight" }))
        .await
        .unwrap();
    assert!(sentinel.is_file());
    m2.app
        .dispatch("themes.alive", json!({ "alive": true }))
        .await
        .unwrap();
    m2.clock
        .advance(Duration::from_millis(ALIVE_FRESH_MS + 500));
    m2.themes.shutdown_with_visibility(false);
    assert!(sentinel.is_file());
    m2.themes.shutdown_with_visibility(true);
    assert!(!sentinel.exists());

    let m3 = mount_at(dir.path(), &server.base, None);
    m3.app
        .dispatch("themes.activate", json!({ "id": "midnight" }))
        .await
        .unwrap();
    assert!(sentinel.is_file());
    m3.app
        .dispatch("themes.alive", json!({ "alive": false }))
        .await
        .unwrap();
    m3.themes.shutdown();
    assert!(sentinel.is_file());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn themes_mark_reload_rpc_marks_sentinel_and_survives_restart() {
    let server = seeded_server().await;
    let dir = tempfile::tempdir().unwrap();
    let sentinel = sentinel_path(dir.path());

    let first = mount_at(dir.path(), &server.base, None);
    let before = first
        .app
        .dispatch("themes.mark_reload", json!(null))
        .await
        .unwrap();
    assert_eq!(before, json!(false));

    install_and_activate(&first).await;
    assert!(sentinel.is_file());
    let marked = first
        .app
        .dispatch("themes.mark_reload", json!(null))
        .await
        .unwrap();
    assert_eq!(marked, json!(true));

    let raw = std::fs::read_to_string(&sentinel).unwrap();
    let parsed = parse_sentinel(&raw).expect("valid sentinel");
    assert_eq!(parsed.id, "midnight");
    assert!(parsed.reload);

    let state_file = dir.path().join("state").join("themes.json");
    let wait_until = std::time::Instant::now() + Duration::from_secs(5);
    while !state_file.is_file() {
        assert!(
            std::time::Instant::now() < wait_until,
            "themes.json was not written"
        );
        tokio::time::sleep(Duration::from_millis(15)).await;
    }
    first.themes.shutdown();
    drop(first);

    let second = mount_at(dir.path(), &closed_base(), None);
    assert_eq!(second.themes.active().id.as_deref(), Some("midnight"));
    second.themes.shutdown();
}
