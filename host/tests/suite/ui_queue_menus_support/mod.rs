#![allow(dead_code)]

use crate::common::{self, Fixture, eventually};
use sc_api::testing::{Hit, Reply, Server, endpoints};
use serde_json::{Value, json};

pub fn track(id: u64, title: &str, artist: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "genre": "Synthwave",
        "duration": 180_000 + id * 1_000,
        "playback_count": 50_000 + id * 100,
        "likes_count": 1_200 + id * 10,
        "permalink_url": format!("https://soundcloud.com/{artist}/track-{id}"),
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": {
            "id": id + 100,
            "urn": format!("soundcloud:users:{}", id + 100),
            "username": artist
        }
    })
}

pub fn playlist(id: u64, title: &str, owner_id: u64, owner: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:playlists:{id}"),
        "title": title,
        "genre": "Synthwave",
        "track_count": 4,
        "likes_count": 20,
        "sharing": "public",
        "permalink_url": format!("https://soundcloud.com/{owner}/sets/{id}"),
        "artwork_url": format!("https://i1.sndcdn.com/artworks-pl-{id}-large.jpg"),
        "user": {
            "id": owner_id,
            "urn": format!("soundcloud:users:{owner_id}"),
            "username": owner
        }
    })
}

fn answer(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or("");
    let body = match path {
        "/me" => return Reply::json(200, common::USER),
        "/me/subscription" => json!({ "premium": true }),
        "/me/likes/tracks" => {
            let items: Vec<Value> = (1..=60)
                .map(|i| track(i, &format!("Track {i}"), &format!("Artist {}", (i % 5) + 1)))
                .collect();
            json!({ "collection": items, "has_more": false })
        }
        "/me/playlists" => json!({
            "collection": [playlist(501, "My Mix", 42, "tester")],
            "has_more": false
        }),
        "/me/likes/playlists" => json!({
            "collection": [playlist(601, "Saved Mix", 99, "Curator")],
            "has_more": false
        }),
        "/playlists/soundcloud%3Aplaylists%3A501/tracks" => json!({
            "collection": [track(1, "Track 1", "Artist 2"), track(2, "Track 2", "Artist 3")],
            "has_more": false
        }),
        "/superlikes" => json!({ "collection": [track(1, "Track 1", "Artist 2")] }),
        "/superlikes/quota" => json!({ "used": 1, "limit": Value::Null }),
        "/dislikes" => json!({ "collection": [] }),
        "/me/followings" => json!({ "collection": [], "has_more": false }),
        "/me/followings/tracks" => json!({ "collection": [], "has_more": false }),
        "/history" => json!({ "collection": [], "hasMore": false }),
        p if p.starts_with("/me/likes/tracks/") => json!({ "ok": true }),
        p if p.starts_with("/tracks/") && p.ends_with("/stream") => return common::answer(hit),
        "/audio/1" => return common::answer(hit),
        _ => json!({}),
    };
    Reply::json(200, &body.to_string())
}

pub async fn start_host() -> (Server, Fixture, String) {
    let api = Server::start(answer).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;
    wait_slice(&fixture, "auth validated", sc_auth::SLICE_KEY, |v| {
        v["validated"] == true
    })
    .await;
    (api, fixture, cookie)
}

pub async fn wait_slice(
    fixture: &Fixture,
    label: &str,
    key: &str,
    pred: impl Fn(&Value) -> bool + Copy,
) {
    let owned = key.to_owned();
    eventually(label, || {
        let store = fixture.host.app().store().clone();
        let owned = owned.clone();
        async move { store.get(&owned).is_some_and(|v| pred(&v.value)) }
    })
    .await;
}

pub fn menu_item_ids(menu: &Value) -> Vec<String> {
    menu["groups"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|g| g["items"].as_array().into_iter().flatten())
        .filter_map(|item| item["id"].as_str().map(str::to_owned))
        .collect()
}

pub fn find_menu_item<'a>(menu: &'a Value, id: &str) -> Option<&'a Value> {
    menu["groups"]
        .as_array()?
        .iter()
        .flat_map(|g| g["items"].as_array().into_iter().flatten())
        .find(|item| item["id"].as_str() == Some(id))
}
