use crate::common;
use crate::ui_search_support;

use std::future::Future;
use std::time::Duration;

use sc_api::testing::{Server, endpoints};
use scd_host::{
    UI_SEARCH_COLLECTIONS_KEY, UI_SEARCH_HEADER_KEY, UI_SEARCH_LYRICS_KEY, UI_SEARCH_MOMENTS_KEY,
    UI_SEARCH_STATE_KEY, UI_SEARCH_STRIPS_KEY, UI_SEARCH_TRACKS_KEY,
};
use serde_json::{Value, json};
use ui_search_support::search_answer;

const WAIT_TIMEOUT: Duration = Duration::from_secs(15);

async fn within<T>(label: &str, fut: impl Future<Output = T>) -> T {
    tokio::time::timeout(WAIT_TIMEOUT, fut)
        .await
        .unwrap_or_else(|_| {
            panic!(
                "timed out after {}s waiting for {label}",
                WAIT_TIMEOUT.as_secs()
            )
        })
}

async fn rpc(f: &common::Fixture, c: &str, method: &str, args: Value) -> Value {
    within(&format!("rpc {method}"), f.rpc(c, method, args)).await
}

async fn wait_slice(
    fixture: &common::Fixture,
    label: &str,
    key: &'static str,
    pred: impl Fn(&Value) -> bool + Copy,
) -> Value {
    let store = fixture.host.app().store().clone();
    let found = tokio::time::timeout(WAIT_TIMEOUT, async {
        loop {
            if let Some(slice) = store.get(key)
                && pred(&slice.value)
            {
                return (*slice.value).clone();
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
    found.unwrap_or_else(|_| {
        let last = store.get(key).map(|s| (*s.value).clone());
        panic!(
            "timed out after {}s waiting for {label} (slice {key}, last={last:?})",
            WAIT_TIMEOUT.as_secs()
        )
    })
}

async fn boot() -> (Server, common::Fixture, String) {
    let api = within("start search api server", Server::start(search_answer)).await;
    let closed = within("start closed server", Server::closed()).await;
    let api_base = api.base.clone();
    let fixture = within(
        "start host fixture",
        common::start_custom(common::legacy_files, move |setup| {
            setup.api = endpoints(&api_base, &api_base, &closed);
            setup.bases = common::bases(&api_base);
        }),
    )
    .await;
    let cookie = within("fixture login", fixture.login()).await;
    wait_slice(&fixture, "auth validated", sc_auth::SLICE_KEY, |v| {
        v["validated"] == true
    })
    .await;
    rpc(
        &fixture,
        &cookie,
        "ui.search_mount",
        json!({ "mounted": true }),
    )
    .await;
    (api, fixture, cookie)
}

async fn type_now(f: &common::Fixture, c: &str, text: &str) {
    rpc(
        f,
        c,
        "library.type",
        json!({ "box": "search", "text": text, "now": true }),
    )
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn catalog_search_paging_kinds_and_play_rules() {
    let (_api, f, c) = boot().await;
    type_now(&f, &c, "night").await;
    let tracks = wait_slice(&f, "catalog tracks", UI_SEARCH_TRACKS_KEY, |v| {
        v["tracks"].as_array().is_some_and(|a| a.len() == 3)
    })
    .await;
    let lyrics = wait_slice(&f, "catalog lyrics", UI_SEARCH_LYRICS_KEY, |v| {
        v["hits"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;
    let strips = wait_slice(&f, "catalog strips", UI_SEARCH_STRIPS_KEY, |v| {
        v["chips"].as_array().is_some_and(|a| a.len() == 4)
    })
    .await;
    assert_eq!(tracks["more"], true);
    assert_eq!(tracks["tracks"][1]["title"], "Snip Preview");
    assert!(tracks["tracks"][1].get("locked").is_none());
    let chip = |kind: &str| {
        strips["chips"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["kind"] == kind)
            .cloned()
            .unwrap()
    };
    assert_eq!(
        chip("artist")["image_raw"],
        "https://i1.sndcdn.com/avatars-kavinsky-large.jpg"
    );
    assert_eq!(chip("user")["image_raw"], Value::Null);
    assert_eq!(
        lyrics["hits"][0]["matched_line"],
        "synthetic rain across the neon road"
    );
    assert_eq!(strips["chips"].as_array().unwrap().len(), 4);

    rpc(&f, &c, "ui.search_more", json!({ "scope": "tracks" })).await;
    let paged = wait_slice(&f, "page 2 loaded", UI_SEARCH_TRACKS_KEY, |v| {
        v["tracks"].as_array().is_some_and(|a| a.len() == 4)
    })
    .await;
    assert_eq!(paged["more"], false);

    assert_eq!(
        rpc(
            &f,
            &c,
            "ui.search_play_track",
            json!({ "source": "tracks", "urn": "soundcloud:tracks:10" }),
        )
        .await,
        json!(true)
    );
    let queue = wait_slice(
        &f,
        "queue keeps preview-policy tracks",
        "player.queue",
        |v| v["tracks"].as_array().is_some_and(|a| a.len() == 4),
    )
    .await;
    assert_eq!(
        queue["tracks"],
        json!([
            "soundcloud:tracks:10",
            "soundcloud:tracks:11",
            "soundcloud:tracks:12",
            "soundcloud:tracks:13"
        ])
    );

    let header = wait_slice(&f, "history updated", UI_SEARCH_HEADER_KEY, |v| {
        v["history"]
            .as_array()
            .is_some_and(|h| h.first() == Some(&json!("night")))
    })
    .await;
    assert_eq!(header["searching"], true);

    rpc(&f, &c, "library.search_prefs", json!({ "layout": "list" })).await;
    rpc(&f, &c, "ui.search_set_kind", json!({ "kind": "playlists" })).await;
    wait_slice(&f, "playlists kind", UI_SEARCH_STATE_KEY, |v| {
        v["kind"] == "playlists"
    })
    .await;
    let cols = wait_slice(&f, "playlists loaded", UI_SEARCH_COLLECTIONS_KEY, |v| {
        v["playlists"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;
    assert_eq!(cols["playlists"][0]["title"], "Drive Mix");

    for (method, arg) in [
        (
            "ui.search_play_collection",
            json!({ "kind": "playlist", "id": "soundcloud:playlists:50" }),
        ),
        (
            "ui.search_play_collection",
            json!({ "kind": "album", "id": "alb-1" }),
        ),
        ("ui.search_play_artist", json!({ "id": "art-1" })),
    ] {
        assert_eq!(rpc(&f, &c, method, arg).await, json!(true));
    }
    rpc(&f, &c, "ui.search_mount", json!({ "mounted": false })).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn genre_vibe_soundcloud_links_and_moments_work() {
    let (_api, f, c) = boot().await;
    rpc(&f, &c, "ui.search_pick_genre", json!({ "genre": "lofi" })).await;
    let vibe = wait_slice(&f, "vibe ready", UI_SEARCH_TRACKS_KEY, |v| {
        v["mode"] == "vibe" && v["tracks"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;
    assert_eq!(vibe["tracks"][0]["title"], "Vibe Drift");

    rpc(
        &f,
        &c,
        "library.search_prefs",
        json!({ "mode": "soundcloud" }),
    )
    .await;
    let sc = wait_slice(&f, "soundcloud ready", UI_SEARCH_TRACKS_KEY, |v| {
        v["mode"] == "soundcloud" && v["tracks"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;
    wait_slice(&f, "soundcloud strips", UI_SEARCH_STRIPS_KEY, |v| {
        v["mode"] == "soundcloud"
            && v["sc_playlist_chips"]
                .as_array()
                .is_some_and(|a| a.len() == 1)
    })
    .await;
    assert_eq!(sc["tracks"][0]["title"], "SC Live Track");

    rpc(&f, &c, "library.search_prefs", json!({ "view": "moments" })).await;
    let moments = wait_slice(&f, "moments ready", UI_SEARCH_MOMENTS_KEY, |v| {
        v["status"] == "ready" && v["tracks"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;
    assert_eq!(moments["tail"], true);

    rpc(&f, &c, "library.search_prefs", json!({ "view": "covers" })).await;
    type_now(&f, &c, "https://soundcloud.com/a/b").await;
    let resolved = wait_slice(&f, "link resolved", UI_SEARCH_HEADER_KEY, |v| {
        v["link"]["status"] == "resolved"
    })
    .await;
    assert_eq!(resolved["link"]["route"], "/track/soundcloud%3Atracks%3A99");

    type_now(&f, &c, "https://soundcloud.com/a/gone").await;
    let failed = wait_slice(&f, "link failed", UI_SEARCH_HEADER_KEY, |v| {
        v["link"]["status"] == "failed"
    })
    .await;
    assert_eq!(failed["link"]["failure"], "not_found");
    rpc(&f, &c, "ui.search_mount", json!({ "mounted": false })).await;
}
