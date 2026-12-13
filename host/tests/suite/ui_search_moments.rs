use crate::common;

use std::time::Duration;

use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::Change;
use scd_host::UI_SEARCH_MOMENTS_KEY;
use serde_json::{Value, json};

const WAIT: Duration = Duration::from_secs(15);

fn short_track(id: u64, title: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "genre": "Synthwave",
        "duration": 350,
        "playback_count": 1000,
        "likes_count": 50,
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": { "id": id + 100, "urn": format!("soundcloud:users:{}", id + 100), "username": "Artist" }
    })
}

fn moments_search_answer(hit: &Hit) -> Reply {
    let (path, _) = hit.path.split_once('?').unwrap_or((&hit.path, ""));
    let body = match path {
        "/me" => return Reply::json(200, common::USER),
        "/me/subscription" => json!({ "premium": true }),
        "/search/db/tracks" => json!({
            "collection": [
                short_track(10, "First Moment"),
                short_track(11, "Second Moment"),
                short_track(12, "Third Moment"),
            ],
            "has_more": false
        }),
        p if p.starts_with("/tracks/") && p.ends_with("/stream") => return common::answer(hit),
        "/audio/1" => return common::answer(hit),
        _ => json!({ "collection": [], "has_more": false }),
    };
    Reply::json(200, &body.to_string())
}

async fn wait_slice(
    fixture: &common::Fixture,
    label: &str,
    key: &'static str,
    pred: impl Fn(&Value) -> bool + Copy,
) -> Value {
    let store = fixture.host.app().store().clone();
    tokio::time::timeout(WAIT, async {
        loop {
            if let Some(slice) = store.get(key)
                && pred(&slice.value)
            {
                return (*slice.value).clone();
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("timed out waiting for {label}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn search_moments_auto_advances_on_preview_end_and_skips_hidden_publishes() {
    let api = Server::start(moments_search_answer).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;
    wait_slice(&fixture, "auth", sc_auth::SLICE_KEY, |v| {
        v["validated"] == true
    })
    .await;

    fixture
        .rpc(&cookie, "ui.search_mount", json!({ "mounted": true }))
        .await;
    fixture
        .rpc(
            &cookie,
            "library.type",
            json!({ "box": "search", "text": "synth", "now": true }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "library.search_prefs",
            json!({ "view": "moments" }),
        )
        .await;

    let first = wait_slice(&fixture, "moments ready", UI_SEARCH_MOMENTS_KEY, |v| {
        v["status"] == "ready" && v["tracks"].as_array().is_some_and(|a| a.len() == 3)
    })
    .await;
    assert_eq!(first["index"], 0);

    let mut rx = fixture.host.app().store().bus().subscribe();
    let advanced = wait_slice(&fixture, "auto-advance to 1", UI_SEARCH_MOMENTS_KEY, |v| {
        v["index"].as_u64().is_some_and(|i| i >= 1)
    })
    .await;
    assert_eq!(advanced["index"], 1);

    let mut step_publishes = Vec::new();
    while let Ok(msg) = rx.try_recv() {
        if let Change::Slice(slice) = msg
            && slice.key.as_ref() == UI_SEARCH_MOMENTS_KEY
        {
            step_publishes.push(slice.value["index"].as_u64());
        }
    }
    assert!(step_publishes.windows(2).all(|pair| pair[0] != pair[1]));
    assert!(step_publishes.contains(&Some(1)));

    fixture.host.set_surface("main", false);
    tokio::time::timeout(WAIT, async {
        while fixture.host.app().drawing() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("surface hidden");
    tokio::time::sleep(Duration::from_millis(40)).await;
    let mut hidden_rx = fixture.host.app().store().bus().subscribe();

    tokio::time::sleep(Duration::from_millis(900)).await;
    let mut hidden_publishes = 0usize;
    while let Ok(msg) = hidden_rx.try_recv() {
        if let Change::Slice(slice) = msg
            && slice.key.as_ref() == UI_SEARCH_MOMENTS_KEY
        {
            hidden_publishes += 1;
        }
    }
    assert_eq!(hidden_publishes, 0);

    fixture.host.set_surface("main", true);
    let shown = wait_slice(&fixture, "caught up on show", UI_SEARCH_MOMENTS_KEY, |v| {
        v["index"].as_u64().is_some_and(|i| i >= 2)
    })
    .await;
    assert!(shown["index"].as_u64().unwrap() >= 2);
    fixture
        .rpc(&cookie, "ui.search_mount", json!({ "mounted": false }))
        .await;
}
