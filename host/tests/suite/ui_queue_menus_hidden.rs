use crate::common;
use crate::ui_queue_menus_support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use common::eventually;
use sc_app::Change;
use scd_host::{UI_CONTEXT_MENU_KEY, UI_QUEUE_HEAD_KEY, UI_QUEUE_LIST_KEY};
use serde_json::json;
use ui_queue_menus_support::{find_menu_item, menu_item_ids, start_host, track, wait_slice};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn context_menu_surfaces_and_playlist_menu() {
    let (_api, fixture, cookie) = start_host().await;
    let list = vec![
        track(1, "Nightcall", "Kavinsky"),
        track(2, "Acid Rain", "Lorn"),
        track(3, "Resonance", "HOME"),
    ];
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": list[0], "queue": list }),
        )
        .await;
    fixture.rpc(&cookie, "player.pause", json!(null)).await;
    wait_slice(
        &fixture,
        "queue track 1 published",
        "track:soundcloud:tracks:1",
        |v| v["title"] == "Nightcall",
    )
    .await;
    wait_slice(
        &fixture,
        "queue track 2 published",
        "track:soundcloud:tracks:2",
        |v| v["title"] == "Acid Rain",
    )
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.menu_open_track",
            json!({
                "urn": "soundcloud:tracks:1",
                "surface": "queue",
                "queue_index": 0,
                "x": 100.0,
                "y": 100.0
            }),
        )
        .await;
    let now_menu = fixture
        .host
        .app()
        .store()
        .get(UI_CONTEXT_MENU_KEY)
        .unwrap()
        .value;
    assert!(now_menu.is_object(), "now_menu should be open: {now_menu}");
    assert!(
        !menu_item_ids(&now_menu)
            .iter()
            .any(|id| id == "remove_from_queue")
    );

    fixture
        .rpc(
            &cookie,
            "ui.menu_open_track",
            json!({
                "urn": "soundcloud:tracks:2",
                "surface": "queue",
                "queue_index": 1,
                "x": 100.0,
                "y": 100.0
            }),
        )
        .await;
    let next_menu = fixture
        .host
        .app()
        .store()
        .get(UI_CONTEXT_MENU_KEY)
        .unwrap()
        .value;
    assert!(
        menu_item_ids(&next_menu)
            .iter()
            .any(|id| id == "remove_from_queue")
    );

    fixture
        .rpc(
            &cookie,
            "ui.menu_open_track",
            json!({
                "urn": "soundcloud:tracks:2",
                "surface": "search",
                "x": 100.0,
                "y": 100.0
            }),
        )
        .await;
    let search_menu = fixture
        .host
        .app()
        .store()
        .get(UI_CONTEXT_MENU_KEY)
        .unwrap()
        .value;
    assert!(
        menu_item_ids(&search_menu)
            .iter()
            .any(|id| id == "moments_from_here")
    );
    assert!(find_menu_item(&search_menu, "download_cover").is_some());

    let copied = fixture
        .rpc(&cookie, "ui.menu_run", json!({ "id": "copy_label" }))
        .await;
    assert_eq!(copied["copy_text"], json!("Lorn - Acid Rain"));

    fixture
        .rpc(
            &cookie,
            "library.open",
            json!({ "key": { "list": "my_playlists" } }),
        )
        .await;
    wait_slice(
        &fixture,
        "playlist loaded",
        "playlist:soundcloud:playlists:501",
        |v| v["title"] == "My Mix",
    )
    .await;
    fixture
        .rpc(
            &cookie,
            "ui.menu_open_playlist",
            json!({ "urn": "soundcloud:playlists:501", "x": 80.0, "y": 80.0 }),
        )
        .await;
    let pl_menu = fixture
        .host
        .app()
        .store()
        .get(UI_CONTEXT_MENU_KEY)
        .unwrap()
        .value;
    let pl_ids = menu_item_ids(&pl_menu);
    assert!(pl_ids.iter().any(|id| id == "pl_play"));
    assert!(pl_ids.iter().any(|id| id == "pl_toggle_pin"));
    assert!(pl_ids.iter().any(|id| id == "pl_save_offline"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn hidden_window_gates_queue_menu_and_hover_preview() {
    let (_api, fixture, cookie) = start_host().await;
    let list = vec![
        track(1, "Nightcall", "Kavinsky"),
        track(2, "Acid Rain", "Lorn"),
        track(3, "Resonance", "HOME"),
    ];
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": list[0], "queue": list }),
        )
        .await;
    fixture
        .rpc(&cookie, "ui.set_queue_open", json!({ "open": true }))
        .await;
    wait_slice(&fixture, "queue settled", UI_QUEUE_HEAD_KEY, |v| {
        v["upcoming_count"] == 2
    })
    .await;

    fixture.host.set_surface("main", false);
    let app = fixture.host.app().clone();
    eventually("drawing off", || {
        let app = app.clone();
        async move { !app.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;

    let publishes = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&publishes);
    let mut rx = app.store().bus().subscribe();
    let watch = tokio::spawn(async move {
        while let Ok(change) = rx.recv().await {
            if let Change::Slice(slice) = change
                && matches!(
                    slice.key.as_ref(),
                    UI_QUEUE_HEAD_KEY | UI_QUEUE_LIST_KEY | UI_CONTEXT_MENU_KEY
                )
            {
                counter.fetch_add(1, Ordering::SeqCst);
            }
        }
    });

    fixture
        .rpc(
            &cookie,
            "player.queue_add_end",
            json!({ "tracks": [track(9, "Hidden Track", "Ghost")] }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "ui.hover_track",
            json!({ "urn": "soundcloud:tracks:2", "preview": true, "hard": false }),
        )
        .await;
    tokio::time::sleep(Duration::from_millis(160)).await;
    assert_eq!(publishes.load(Ordering::SeqCst), 0);
    assert_eq!(
        app.store()
            .get(sc_player::PREVIEW_KEY)
            .map(|s| s.value["phase"].clone()),
        Some(json!("idle"))
    );
    watch.abort();

    fixture.host.set_surface("main", true);
    wait_slice(
        &fixture,
        "queue catches up on show",
        UI_QUEUE_HEAD_KEY,
        |v| v["upcoming_count"] == 3,
    )
    .await;
}
