mod common;

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use scd_dialogs::{
    BUSY, DialogMode, DialogRunner, DialogSpec, DialogsConfig, LOCAL_AUDIO_EXTENSIONS,
    UPLOAD_AUDIO_EXTENSIONS,
};
use serde_json::json;
use tokio::sync::{Notify, oneshot};

use common::{app_with, app_with_runner};

fn scripted(replies: Vec<Vec<PathBuf>>) -> (DialogRunner, Arc<Mutex<Vec<DialogSpec>>>) {
    let queue = Arc::new(Mutex::new(VecDeque::from(replies)));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen_ref = Arc::clone(&seen);
    let runner: DialogRunner = Arc::new(move |spec| {
        seen_ref.lock().unwrap().push(spec);
        let reply = queue.lock().unwrap().pop_front().unwrap_or_default();
        Box::pin(async move { Ok(reply) })
    });
    (runner, seen)
}

#[tokio::test]
async fn pick_and_cancel_round_trip_through_rpc() {
    let (runner, seen) = scripted(vec![
        vec![
            PathBuf::from("/music/one.flac"),
            PathBuf::from("/music/two.mp3"),
        ],
        vec![
            PathBuf::from("/music/first.wav"),
            PathBuf::from("/music/extra.wav"),
        ],
        vec![],
        vec![PathBuf::from("/new-storage")],
    ]);
    let (dir, app, _) = app_with_runner(runner);

    let multi = app
        .dispatch(
            "dialogs.pick",
            json!({
                "purpose": "localFiles",
                "title": "Add tracks",
                "label": "Audio files"
            }),
        )
        .await
        .unwrap();
    assert_eq!(multi, json!(["/music/one.flac", "/music/two.mp3"]));

    let single = app
        .dispatch(
            "dialogs.pick",
            json!({
                "purpose": "uploadAudio",
                "label": "Audio"
            }),
        )
        .await
        .unwrap();
    assert_eq!(single, json!(["/music/first.wav"]));

    let cancelled = app
        .dispatch("dialogs.pick", json!({ "purpose": "chatImages" }))
        .await
        .unwrap();
    assert_eq!(cancelled, json!([]));

    let storage = app
        .dispatch("dialogs.pick", json!({ "purpose": "storageFolder" }))
        .await
        .unwrap();
    assert_eq!(storage, json!(["/new-storage"]));

    let specs = seen.lock().unwrap();
    assert_eq!(specs.len(), 4);
    assert_eq!(specs[0].mode, DialogMode::Files);
    assert_eq!(specs[0].title.as_deref(), Some("Add tracks"));
    assert_eq!(
        specs[0].filter.as_ref().unwrap().extensions,
        LOCAL_AUDIO_EXTENSIONS
    );
    assert_eq!(specs[1].mode, DialogMode::File);
    assert_eq!(
        specs[1].filter.as_ref().unwrap().extensions,
        UPLOAD_AUDIO_EXTENSIONS
    );
    assert_eq!(specs[2].mode, DialogMode::Files);
    assert_eq!(specs[3].mode, DialogMode::Folder);
    assert_eq!(specs[3].directory.as_deref(), Some(dir.path()));
}

#[tokio::test]
async fn save_enforces_extension_and_handles_cancel() {
    let (runner, seen) = scripted(vec![
        vec![PathBuf::from("/out/my-eq")],
        vec![PathBuf::from("/out/Artist - Pt. 2")],
        vec![PathBuf::from("/out/cover.JPG")],
        vec![],
    ]);
    let (_dir, app, _) = app_with_runner(runner);

    let eq = app
        .dispatch(
            "dialogs.save",
            json!({
                "purpose": { "kind": "eqPreset", "format": "graphicEq" },
                "label": "EQ Preset"
            }),
        )
        .await
        .unwrap();
    assert_eq!(eq, json!("/out/my-eq.txt"));

    let track = app
        .dispatch(
            "dialogs.save",
            json!({
                "purpose": { "kind": "trackAudio" },
                "name": "Artist - Pt. 2",
                "label": "Audio"
            }),
        )
        .await
        .unwrap();
    assert_eq!(track, json!("/out/Artist - Pt. 2.m4a"));

    let cover = app
        .dispatch(
            "dialogs.save",
            json!({
                "purpose": { "kind": "cover", "extension": "jpg" },
                "name": "Artist - Cover"
            }),
        )
        .await
        .unwrap();
    assert_eq!(cover, json!("/out/cover.JPG"));

    let cancelled = app
        .dispatch("dialogs.save", json!({ "purpose": { "kind": "obsText" } }))
        .await
        .unwrap();
    assert_eq!(cancelled, serde_json::Value::Null);

    let specs = seen.lock().unwrap();
    assert_eq!(
        specs[0].file_name.as_deref(),
        Some("soundcloud-graphiceq.txt")
    );
    assert_eq!(specs[1].file_name.as_deref(), Some("Artist - Pt. 2.m4a"));
    assert_eq!(specs[2].file_name.as_deref(), Some("Artist - Cover.jpg"));
    assert_eq!(specs[3].file_name.as_deref(), Some("now-playing.txt"));
}

#[tokio::test]
async fn concurrent_request_returns_busy_until_first_closes() {
    let opened = Arc::new(Notify::new());
    let (release_tx, release_rx) = oneshot::channel::<Vec<PathBuf>>();
    let release_rx = Arc::new(Mutex::new(Some(release_rx)));
    let opened_ref = Arc::clone(&opened);

    let runner: DialogRunner = Arc::new(move |_| {
        let opened = Arc::clone(&opened_ref);
        let rx = release_rx.lock().unwrap().take();
        Box::pin(async move {
            opened.notify_one();
            match rx {
                Some(rx) => Ok(rx.await.unwrap_or_default()),
                None => Ok(vec![PathBuf::from("/after-busy.txt")]),
            }
        })
    });
    let (_dir, app, _) = app_with_runner(runner);

    let first_app = app.clone();
    let first = tokio::spawn(async move {
        first_app
            .dispatch("dialogs.pick", json!({ "purpose": "exportFolder" }))
            .await
    });
    opened.notified().await;

    let busy_pick = app
        .dispatch("dialogs.pick", json!({ "purpose": "localFolders" }))
        .await
        .unwrap_err();
    assert_eq!(busy_pick.code, BUSY);

    let busy_save = app
        .dispatch("dialogs.save", json!({ "purpose": { "kind": "obsText" } }))
        .await
        .unwrap_err();
    assert_eq!(busy_save.code, BUSY);

    release_tx.send(vec![PathBuf::from("/exports")]).unwrap();
    assert_eq!(first.await.unwrap().unwrap(), json!(["/exports"]));

    let next = app
        .dispatch("dialogs.save", json!({ "purpose": { "kind": "obsText" } }))
        .await
        .unwrap();
    assert_eq!(next, json!("/after-busy.txt"));
}

#[tokio::test]
async fn rejects_unknown_fields_and_invalid_cover_extension() {
    let (runner, _) = scripted(vec![]);
    let (_dir, app, _) = app_with_runner(runner);

    let unknown = app
        .dispatch(
            "dialogs.pick",
            json!({ "purpose": "uploadAudio", "bogus": true }),
        )
        .await
        .unwrap_err();
    assert_eq!(unknown.code, sc_rpc::RpcError::BAD_ARGS);

    let bad_ext = app
        .dispatch(
            "dialogs.save",
            json!({ "purpose": { "kind": "cover", "extension": "svg" } }),
        )
        .await
        .unwrap_err();
    assert_eq!(bad_ext.code, sc_rpc::RpcError::BAD_ARGS);
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn macos_without_window_returns_unavailable_error() {
    let (_dir, app, _) = app_with(DialogsConfig::default());
    let err = app
        .dispatch("dialogs.pick", json!({ "purpose": "uploadAudio" }))
        .await
        .unwrap_err();
    assert_eq!(err.code, scd_dialogs::UNAVAILABLE);
}
