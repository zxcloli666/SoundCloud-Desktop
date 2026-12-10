use crate::common;
use crate::ui_import_support;

use std::time::Duration;

use common::{eventually, slice, subscribe};
use sc_api::testing::Gate;
use sc_app::Change;
use sc_import::{Import, ImportPhase};
use sc_library::{Library, UploadPhase};
use scd_host::{UI_IMPORT_PLAYLISTS_KEY, UI_TOASTS_KEY, UI_UPLOAD_DIALOG_KEY};
use serde_json::{Value, json};
use ui_import_support::{
    normalized_upload_dialog, start_import_fixture, start_picked_upload, toast_count,
    wait_upload_phase,
};

async fn run_hidden_parity(hide: bool) -> (Value, Value) {
    let (fixture, _api) = start_import_fixture(None).await;
    let cookie = fixture.login().await;
    let mut rx = fixture.host.app().store().bus().subscribe();

    if hide {
        fixture.host.set_surface("main", false);
        tokio::time::sleep(Duration::from_millis(60)).await;
        while rx.try_recv().is_ok() {}
    }

    fixture
        .rpc(&cookie, "import.open_dialog", Value::Null)
        .await;
    fixture
        .rpc(
            &cookie,
            "import.start",
            json!({ "kind": "text", "text": "Kavinsky - Nightcall" }),
        )
        .await;
    eventually("import reaches review", || {
        let import = fixture.host.app().state::<Import>().clone();
        async move { import.state().phase == ImportPhase::Review }
    })
    .await;
    fixture
        .rpc(
            &cookie,
            "import.set_destination",
            json!({ "mode": "existing" }),
        )
        .await;

    let upload_id = start_picked_upload(&fixture, &cookie, "Hidden Track").await;
    wait_upload_phase(&fixture, &upload_id, UploadPhase::Done).await;

    if hide {
        tokio::time::sleep(Duration::from_millis(120)).await;
        let mut hidden_publishes = 0usize;
        while let Ok(change) = rx.try_recv() {
            if let Change::Slice(changed) = change
                && (changed.key.as_ref() == UI_IMPORT_PLAYLISTS_KEY
                    || changed.key.as_ref() == UI_UPLOAD_DIALOG_KEY)
            {
                hidden_publishes += 1;
            }
        }
        assert_eq!(hidden_publishes, 0, "hidden surface must publish 0 slices");

        fixture.host.set_surface("main", true);
    }

    eventually("ui slices settled", || {
        let store = fixture.host.app().store().clone();
        async move {
            let pl_ready = store
                .get(UI_IMPORT_PLAYLISTS_KEY)
                .and_then(|s| s.value["items"].as_array().map(Vec::len))
                == Some(2);
            let up_ready = store
                .get(UI_UPLOAD_DIALOG_KEY)
                .is_some_and(|s| s.value["activeId"].is_string());
            pl_ready && up_ready
        }
    })
    .await;

    if hide {
        tokio::time::sleep(Duration::from_millis(80)).await;
        let mut pl_values = Vec::new();
        let mut up_values = Vec::new();
        while let Ok(change) = rx.try_recv() {
            if let Change::Slice(changed) = change {
                if changed.key.as_ref() == UI_IMPORT_PLAYLISTS_KEY {
                    pl_values.push((*changed.value).clone());
                } else if changed.key.as_ref() == UI_UPLOAD_DIALOG_KEY {
                    up_values.push((*changed.value).clone());
                }
            }
        }
        assert!(
            !pl_values.is_empty(),
            "show must publish ui.import_playlists at least once"
        );
        assert!(
            !up_values.is_empty(),
            "show must publish ui.upload_dialog at least once"
        );
        assert!(
            pl_values.windows(2).all(|w| w[0] != w[1]),
            "consecutive equal ui.import_playlists values: {pl_values:?}"
        );
        assert!(
            up_values.windows(2).all(|w| w[0] != w[1]),
            "consecutive equal ui.upload_dialog values: {up_values:?}"
        );
    }

    let store = fixture.host.app().store();
    let playlists = (*store.get(UI_IMPORT_PLAYLISTS_KEY).unwrap().value).clone();
    let upload = normalized_upload_dialog(&store.get(UI_UPLOAD_DIALOG_KEY).unwrap().value);
    (playlists, upload)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn upload_dialog_open_and_close_overlay_work_and_paste_pushes_toast() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(
        &mut socket,
        &[UI_UPLOAD_DIALOG_KEY, UI_IMPORT_PLAYLISTS_KEY, UI_TOASTS_KEY],
    )
    .await;
    assert_eq!(slice(&snapshot, UI_UPLOAD_DIALOG_KEY)["open"], false);
    assert_eq!(
        slice(&snapshot, UI_IMPORT_PLAYLISTS_KEY)["items"],
        json!([])
    );

    let opened = fixture
        .rpc(&cookie, "ui.set_upload_open", json!({ "open": true }))
        .await;
    assert_eq!(opened["open"], true);

    fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    assert_eq!(
        fixture
            .host
            .app()
            .store()
            .get(UI_UPLOAD_DIALOG_KEY)
            .unwrap()
            .value["open"],
        false
    );

    let url = "https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M";
    let kind = fixture
        .rpc(&cookie, "ui.import_paste", json!({ "text": url }))
        .await;
    assert_eq!(kind, "spotify");
    eventually("paste toast is published", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(UI_TOASTS_KEY)
                .and_then(|s| s.value.as_array().cloned())
                .is_some_and(|items| {
                    items.iter().any(|item| {
                        item["key"] == "import.paste.spotify" && item["importLink"] == url
                    })
                })
        }
    })
    .await;

    fixture
        .rpc(&cookie, "import.open_dialog", Value::Null)
        .await;
    assert_eq!(
        fixture
            .rpc(&cookie, "ui.import_paste", json!({ "text": url }))
            .await,
        Value::Null
    );
    fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    assert!(!fixture.host.app().state::<Import>().state().dialog_open);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn import_ui_projection_hidden_changes_publish_on_show_and_match_visible_run() {
    let visible = run_hidden_parity(false).await;
    let hidden = run_hidden_parity(true).await;
    assert_eq!(hidden, visible);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn upload_finished_while_hidden_toasts_once_on_show_and_cancel_cleans_up_while_hidden() {
    let gate = Gate::closed();
    let (fixture, _api) = start_import_fixture(Some(gate.clone())).await;
    let cookie = fixture.login().await;

    let id1 = start_picked_upload(&fixture, &cookie, "First").await;
    wait_upload_phase(&fixture, &id1, UploadPhase::Processing).await;

    fixture.host.set_surface("main", false);
    tokio::time::sleep(Duration::from_millis(50)).await;
    fixture
        .rpc(&cookie, "library.upload_cancel", json!({ "id": id1 }))
        .await;
    eventually("cancelled upload removed while hidden", || {
        let lib = fixture.host.app().state::<Library>().clone();
        let id = id1.clone();
        async move { lib.upload(&id).is_none() && lib.upload_ids().is_empty() }
    })
    .await;

    fixture.host.set_surface("main", true);
    tokio::time::sleep(Duration::from_millis(50)).await;
    let id2 = start_picked_upload(&fixture, &cookie, "Second").await;
    wait_upload_phase(&fixture, &id2, UploadPhase::Processing).await;
    fixture
        .rpc(&cookie, "library.upload_cancel", json!({ "id": id2 }))
        .await;
    eventually("cancel toast shown", || async {
        toast_count(&fixture, "upload.cancelled") == 1
    })
    .await;

    let id3 = start_picked_upload(&fixture, &cookie, "Third").await;
    eventually("third upload tracked while visible", || {
        let store = fixture.host.app().store().clone();
        let lib = fixture.host.app().state::<Library>().clone();
        let id = id3.clone();
        async move {
            lib.upload(&id)
                .is_some_and(|u| u.phase == UploadPhase::Processing)
                && store
                    .get(UI_UPLOAD_DIALOG_KEY)
                    .is_some_and(|s| s.value["activeId"] == id)
        }
    })
    .await;

    fixture.host.set_surface("main", false);
    tokio::time::sleep(Duration::from_millis(50)).await;
    gate.open();
    wait_upload_phase(&fixture, &id3, UploadPhase::Done).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(toast_count(&fixture, "upload.done"), 0);

    fixture.host.set_surface("main", true);
    eventually("done toast shown on show", || async {
        toast_count(&fixture, "upload.done") == 1
    })
    .await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(toast_count(&fixture, "upload.done"), 1);
}
