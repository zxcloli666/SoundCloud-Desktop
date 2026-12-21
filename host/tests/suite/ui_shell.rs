use crate::common;

use common::{eventually, next_slice, slice, subscribe};
use scd_host::{UI_PLAYER_REACTIONS_KEY, UI_PLAYER_TRACK_KEY, UI_SHELL_KEY, UI_TOASTS_KEY};
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn shell_overlay_rpcs_update_slice_and_close_in_priority_order() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[UI_SHELL_KEY, UI_TOASTS_KEY]).await;
    assert_eq!(
        *slice(&snapshot, UI_SHELL_KEY),
        json!({
            "queue_open": false,
            "lyrics_open": false,
            "shortcuts_open": false,
            "sound_open": false,
            "sound_section": "main"
        })
    );
    assert_eq!(*slice(&snapshot, UI_TOASTS_KEY), json!([]));

    let toggled = fixture.rpc(&cookie, "ui.toggle_queue", json!(null)).await;
    assert_eq!(toggled["queue_open"], true);
    assert_eq!(
        next_slice(&mut socket, UI_SHELL_KEY).await["queue_open"],
        true
    );

    let lyrics = fixture
        .rpc(&cookie, "ui.set_lyrics_open", json!({ "open": true }))
        .await;
    assert_eq!(lyrics["lyrics_open"], true);
    assert_eq!(
        next_slice(&mut socket, UI_SHELL_KEY).await["lyrics_open"],
        true
    );

    let shortcuts = fixture
        .rpc(&cookie, "ui.toggle_shortcuts", json!(null))
        .await;
    assert_eq!(shortcuts["shortcuts_open"], true);
    assert_eq!(
        next_slice(&mut socket, UI_SHELL_KEY).await["shortcuts_open"],
        true
    );

    let sound = fixture
        .rpc(&cookie, "ui.open_sound_section", json!({ "section": "eq" }))
        .await;
    assert_eq!(sound["sound_open"], true);
    assert_eq!(sound["sound_section"], "eq");
    assert_eq!(
        next_slice(&mut socket, UI_SHELL_KEY).await["sound_open"],
        true
    );

    let after_sound = fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    assert_eq!(after_sound["sound_open"], false);
    assert_eq!(after_sound["shortcuts_open"], true);

    let after_first = fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    assert_eq!(after_first["shortcuts_open"], false);
    assert_eq!(after_first["lyrics_open"], true);
    assert_eq!(after_first["queue_open"], true);

    let after_second = fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    assert_eq!(after_second["lyrics_open"], false);
    assert_eq!(after_second["queue_open"], true);

    let after_third = fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    assert_eq!(after_third["queue_open"], false);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn theme_notice_events_become_toasts_and_can_be_dismissed() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let _ = subscribe(&mut socket, &[UI_TOASTS_KEY]).await;

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({
                "custom_css": "[data-ui=\"sidebar\"] { opacity: 0.9; }",
                "custom_css_enabled": true
            }),
        )
        .await;

    fixture
        .rpc(&cookie, "themes.panic_toggle", json!(null))
        .await;

    eventually("toast is published from themes.notice", || {
        let store = fixture.host.app().store().clone();
        async move {
            let Some(raw) = store.get(UI_TOASTS_KEY) else {
                return false;
            };
            raw.value.as_array().is_some_and(|items| !items.is_empty())
        }
    })
    .await;

    let items = fixture
        .host
        .app()
        .store()
        .get(UI_TOASTS_KEY)
        .unwrap()
        .value
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["key"], "themes.safe_mode_off");
    let toast_id = items[0]["id"].as_u64().unwrap();
    assert!(toast_id > 0);

    fixture
        .rpc(&cookie, "ui.dismiss_toast", json!({ "id": toast_id }))
        .await;

    eventually("toast is removed after dismiss", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(UI_TOASTS_KEY)
                .and_then(|v| v.value.as_array().map(Vec::is_empty))
                == Some(true)
        }
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn player_views_resolve_track_and_reactions_on_next_without_quality_drop() {
    let fixture = common::start_with(common::legacy_files).await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let _ = subscribe(&mut socket, &[UI_PLAYER_TRACK_KEY, UI_PLAYER_REACTIONS_KEY]).await;

    let tracks = vec![
        json!({
            "id": 201,
            "urn": "soundcloud:tracks:201",
            "title": "Kavinsky - Nightcall",
            "duration": 258000,
            "artwork_url": "https://i1.sndcdn.com/artworks-1-large.jpg",
            "user": { "id": 11, "urn": "soundcloud:users:11", "username": "Kavinsky" }
        }),
        json!({
            "id": 202,
            "urn": "soundcloud:tracks:202",
            "title": "Lorn - Acid Rain",
            "duration": 204000,
            "artwork_url": "https://i1.sndcdn.com/artworks-2-large.jpg",
            "user": { "id": 12, "urn": "soundcloud:users:12", "username": "Lorn" }
        }),
    ];
    fixture
        .rpc(
            &cookie,
            "library.like",
            json!({ "urn": "soundcloud:tracks:201", "on": true }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": tracks[0], "queue": tracks }),
        )
        .await;

    eventually("first track resolved with quality", || {
        let store = fixture.host.app().store().clone();
        async move {
            let Some(v) = store.get(UI_PLAYER_TRACK_KEY) else {
                return false;
            };
            v.value["urn"] == "soundcloud:tracks:201"
                && v.value["title"] == "Nightcall"
                && v.value["quality"] == "hq"
        }
    })
    .await;

    let react1 = fixture
        .host
        .app()
        .store()
        .get(UI_PLAYER_REACTIONS_KEY)
        .unwrap()
        .value;
    assert_eq!(react1["liked"], true);

    fixture.rpc(&cookie, "player.next", json!(null)).await;

    eventually("second track resolved with unliked reaction", || {
        let store = fixture.host.app().store().clone();
        async move {
            let Some(t) = store.get(UI_PLAYER_TRACK_KEY) else {
                return false;
            };
            let Some(r) = store.get(UI_PLAYER_REACTIONS_KEY) else {
                return false;
            };
            t.value["urn"] == "soundcloud:tracks:202"
                && t.value["title"] == "Acid Rain"
                && t.value["artist"] == "Lorn"
                && t.value["duration_ms"] == 204000
                && t.value["quality"] == "hq"
                && r.value["urn"] == "soundcloud:tracks:202"
                && r.value["liked"] == false
        }
    })
    .await;
}
