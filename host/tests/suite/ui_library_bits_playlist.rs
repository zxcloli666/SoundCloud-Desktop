use crate::common;

use std::sync::{Arc, Mutex};

use common::eventually;
use sc_api::testing::{Reply, Server, endpoints};
use scd_host::{UI_PLAYLIST_TRACKS_KEY, UI_TOASTS_KEY};
use serde_json::{Value, json};

fn track(id: u64, title: &str, artist: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "genre": "Synthwave",
        "duration": 200_000,
        "playback_count": 1000 + id,
        "likes_count": 50 + id,
        "created_at": "2026-12-06T12:00:00Z",
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": {
            "id": id + 100,
            "urn": format!("soundcloud:users:{}", id + 100),
            "username": artist,
        }
    })
}

async fn wait_slice(
    fixture: &common::Fixture,
    label: &str,
    key: &'static str,
    pred: impl Fn(&Value) -> bool + Copy,
) -> Value {
    eventually(label, || {
        let store = fixture.host.app().store().clone();
        async move { store.get(key).is_some_and(|v| pred(&v.value)) }
    })
    .await;
    (*fixture.host.app().store().get(key).unwrap().value).clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn playlist_arrange_dedupe_save_sort_emit_undo_toasts_and_restore() {
    let order = Arc::new(Mutex::new(vec![
        "soundcloud:tracks:202".to_owned(),
        "soundcloud:tracks:201".to_owned(),
        "soundcloud:tracks:202".to_owned(),
    ]));
    let api_order = Arc::clone(&order);
    let api = Server::start(move |hit| {
        let path = hit.path.split('?').next().unwrap_or(&hit.path);
        let mk = |u: &str| match u {
            "soundcloud:tracks:201" => track(201, "Alpha", "Kavinsky"),
            _ => track(202, "Beta", "Lorn"),
        };
        if hit.method == "POST" && path == "/playlists/soundcloud%3Aplaylists%3A501/tracks" {
            if let Ok(v) = serde_json::from_str::<Value>(&hit.body)
                && let Some(arr) = v.get("order").and_then(Value::as_array)
            {
                *api_order.lock().unwrap() = arr
                    .iter()
                    .filter_map(|x| x.as_str().map(str::to_owned))
                    .collect();
            }
            return Reply::json(200, "{}");
        }
        let body = match (hit.method.as_str(), path) {
            ("GET", "/me") => return Reply::json(200, common::USER),
            ("GET", "/me/subscription") => json!({ "premium": true }),
            ("GET", "/playlists/soundcloud%3Aplaylists%3A501") => json!({
                "id": 501, "urn": "soundcloud:playlists:501", "title": "Night Drive",
                "sharing": "public", "track_count": api_order.lock().unwrap().len(),
                "user": { "id": 7, "urn": "soundcloud:users:7", "username": "loli" }
            }),
            ("GET", "/playlists/soundcloud%3Aplaylists%3A501/tracks") => {
                let items: Vec<Value> = api_order.lock().unwrap().iter().map(|u| mk(u)).collect();
                json!({ "collection": items, "has_more": false })
            }
            _ => json!({}),
        };
        Reply::json(200, &body.to_string())
    })
    .await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;
    wait_slice(&fixture, "auth ready", sc_auth::SLICE_KEY, |v| {
        v["validated"] == true
    })
    .await;
    fixture
        .rpc(
            &cookie,
            "ui.playlist_mount",
            json!({ "urn": "soundcloud:playlists:501" }),
        )
        .await;
    wait_slice(&fixture, "playlist loaded", UI_PLAYLIST_TRACKS_KEY, |v| {
        v["tracks"].as_array().is_some_and(|a| a.len() == 3)
    })
    .await;

    fixture
        .rpc(&cookie, "ui.playlist_arrange", json!({ "mode": "title" }))
        .await;
    assert_eq!(order.lock().unwrap()[0], "soundcloud:tracks:201");
    wait_slice(&fixture, "arrange undo toast", UI_TOASTS_KEY, |v| {
        v.as_array().is_some_and(|a| {
            a.iter().any(|t| {
                t["key"] == "notice.library.playlistArranged"
                    && t["undo_playlist"] == "soundcloud:playlists:501"
                    && t["tone"] == "ok"
            })
        })
    })
    .await;
    assert_eq!(
        fixture
            .rpc(
                &cookie,
                "ui.playlist_undo_order",
                json!({ "urn": "soundcloud:playlists:501" })
            )
            .await,
        json!(true)
    );
    assert_eq!(
        *order.lock().unwrap(),
        vec![
            "soundcloud:tracks:202",
            "soundcloud:tracks:201",
            "soundcloud:tracks:202"
        ]
    );
    wait_slice(&fixture, "reordered toast", UI_TOASTS_KEY, |v| {
        v.as_array().is_some_and(|a| {
            a.iter()
                .any(|t| t["key"] == "playlist.reordered" && t["tone"] == "ok")
        })
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.playlist_drop_duplicates",
            json!({ "indices": [2] }),
        )
        .await;
    assert_eq!(order.lock().unwrap().len(), 2);
    wait_slice(&fixture, "dupes undo toast", UI_TOASTS_KEY, |v| {
        v.as_array().is_some_and(|a| {
            a.iter().any(|t| {
                t["key"] == "notice.library.playlistDupesRemoved"
                    && t["undo_playlist"] == "soundcloud:playlists:501"
            })
        })
    })
    .await;
    assert_eq!(
        fixture
            .rpc(&cookie, "ui.playlist_undo_order", json!({}))
            .await,
        json!(true)
    );
    assert_eq!(order.lock().unwrap().len(), 3);

    fixture
        .rpc(&cookie, "ui.playlist_set_sort", json!({ "sort": "title" }))
        .await;
    wait_slice(&fixture, "sort applied", UI_PLAYLIST_TRACKS_KEY, |v| {
        v["tracks"]
            .as_array()
            .and_then(|a| a.first())
            .is_some_and(|t| t["urn"] == "soundcloud:tracks:201")
    })
    .await;
    assert_eq!(
        fixture
            .rpc(&cookie, "ui.playlist_save_sort", json!(null))
            .await,
        json!(true)
    );
    assert_eq!(order.lock().unwrap()[0], "soundcloud:tracks:201");
    wait_slice(&fixture, "save_sort undo toast", UI_TOASTS_KEY, |v| {
        v.as_array().is_some_and(|a| {
            a.iter().any(|t| {
                t["key"] == "notice.library.playlistArranged"
                    && t["undo_playlist"] == "soundcloud:playlists:501"
            })
        })
    })
    .await;
    assert_eq!(
        fixture
            .rpc(&cookie, "ui.playlist_undo_order", json!({}))
            .await,
        json!(true)
    );
    assert_eq!(order.lock().unwrap()[0], "soundcloud:tracks:202");
}
