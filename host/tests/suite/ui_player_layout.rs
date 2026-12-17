use crate::common;

use std::time::Duration;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::Change;
use scd_host::{UI_LAYOUTS_KEY, UI_PLAYER_BLOCK_KEY, UI_PLAYER_TRACK_KEY, UI_SCENE_GLOW_KEY};
use serde_json::{Value, json};

fn slice(fixture: &common::Fixture, key: &str) -> Value {
    (*fixture.host.app().store().get(key).unwrap().value).clone()
}

async fn wait_slice(
    fixture: &common::Fixture,
    key: &'static str,
    label: &str,
    pred: impl Fn(&Value) -> bool + Send + Sync + 'static,
) -> Value {
    let store = fixture.host.app().store().clone();
    eventually(label, move || {
        let store = store.clone();
        let ok = store.get(key).is_some_and(|v| pred(&v.value));
        async move { ok }
    })
    .await;
    (*fixture.host.app().store().get(key).unwrap().value).clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn layouts_projection_move_toggle_place_reset_and_pins() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;

    let initial = wait_slice(&fixture, UI_LAYOUTS_KEY, "initial layouts", |v| {
        v["player"]["zones"]["left"] == json!(["like", "dislike", "more"])
            && v["deck"]["zones"]["title"] == json!(["more", "queue"])
            && v["deck"]["zones"]["left"] == json!(["like", "dislike", "sound"])
            && v["sidebarDefault"] == true
            && v["homeDefault"] == true
    })
    .await;
    assert_eq!(initial["stations"][0]["id"], "wave");
    assert_eq!(initial["stations"][0]["locked"], true);
    assert_eq!(
        initial["quick"].as_array().unwrap().last().unwrap()["id"],
        "rest"
    );
    assert_eq!(
        initial["quick"].as_array().unwrap().last().unwrap()["fixed"],
        true
    );

    assert_eq!(slice(&fixture, UI_SCENE_GLOW_KEY)["live"], true);
    assert_eq!(slice(&fixture, UI_SCENE_GLOW_KEY)["coverTint"], false);

    let toggle = json!({ "scope": "stations", "id": "wave" });
    fixture
        .rpc(&cookie, "ui.appearance_layout_toggle", toggle)
        .await;
    assert_eq!(
        slice(&fixture, UI_LAYOUTS_KEY)["stations"][0]["hidden"],
        false
    );

    fixture
        .rpc(
            &cookie,
            "ui.appearance_layout_toggle",
            json!({ "scope": "quick", "id": "likes" }),
        )
        .await;
    wait_slice(&fixture, UI_LAYOUTS_KEY, "sidebar group dirty", |v| {
        v["sidebarDefault"] == false
    })
    .await;
    fixture
        .rpc(
            &cookie,
            "ui.appearance_layout_reset_group",
            json!({ "group": "sidebar" }),
        )
        .await;
    wait_slice(&fixture, UI_LAYOUTS_KEY, "sidebar+quick reset", |v| {
        v["sidebarDefault"] == true
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.appearance_layout_move",
            json!({ "scope": "home", "from": "shelf", "to": "river" }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "ui.appearance_layout_toggle",
            json!({ "scope": "stations", "id": "top_artists" }),
        )
        .await;
    wait_slice(&fixture, UI_LAYOUTS_KEY, "home+stations modified", |v| {
        v["homeDefault"] == false && v["home"][0]["id"] == "shelf"
    })
    .await;
    fixture
        .rpc(
            &cookie,
            "ui.appearance_layout_reset_group",
            json!({ "group": "home" }),
        )
        .await;
    wait_slice(&fixture, UI_LAYOUTS_KEY, "home+stations reset", |v| {
        v["homeDefault"] == true && v["home"][0]["id"] == "river"
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.appearance_layout_place",
            json!({ "scope": "deck", "id": "lyrics", "zone": "title", "before": "queue" }),
        )
        .await;
    wait_slice(
        &fixture,
        UI_LAYOUTS_KEY,
        "deck lyrics placed in title",
        |v| {
            v["deck"]["zones"]["title"] == json!(["more", "lyrics", "queue"])
                && v["deckDefault"] == false
                && v["playerDefault"] == true
        },
    )
    .await;
    fixture
        .rpc(
            &cookie,
            "ui.appearance_layout_reset_group",
            json!({ "group": "deck" }),
        )
        .await;
    wait_slice(&fixture, UI_LAYOUTS_KEY, "deck reset", |v| {
        v["deckDefault"] == true && v["deck"]["zones"]["title"] == json!(["more", "queue"])
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.desktop_pin_playlist",
            json!({ "playlist": { "urn": "pl:1", "title": "First", "artworkUrl": null } }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "settings.desktop_pin_playlist",
            json!({ "playlist": { "urn": "pl:2", "title": "Second", "artworkUrl": null } }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "settings.desktop_reorder_pinned_playlists",
            json!({ "urns": ["pl:1", "pl:2"] }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "settings.desktop_pin_artist",
            json!({ "artist": { "id": "a1", "name": "Alpha", "avatarUrl": null, "path": "/artist/a1" } }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "settings.desktop_pin_artist",
            json!({ "artist": { "id": "a2", "name": "Beta", "avatarUrl": null, "path": "/artist/a2" } }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "settings.desktop_reorder_pinned_artists",
            json!({ "ids": ["a1", "a2"] }),
        )
        .await;
    wait_slice(&fixture, UI_LAYOUTS_KEY, "pins reordered", |v| {
        v["pinnedPlaylists"][0]["urn"] == "pl:1" && v["pinnedArtists"][0]["id"] == "a1"
    })
    .await;
}

fn answer(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or("");
    match (hit.method.as_str(), path) {
        ("GET", "/me") => Reply::json(200, common::USER),
        ("POST", "/blocked") | ("DELETE", _) if path.starts_with("/blocked") => {
            Reply::json(200, r#"{"ok":true}"#)
        }
        ("GET", p) if p.starts_with("/tracks/") && p.ends_with("/stream") => common::answer(hit),
        ("GET", "/audio/1") => common::answer(hit),
        _ => Reply::json(200, "{}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn player_track_album_block_and_hidden_gating() {
    let api = Server::start(answer).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;
    let app = fixture.host.app().clone();
    let store = app.store().clone();

    let track = json!({
        "id": 77,
        "urn": "soundcloud:tracks:77",
        "title": "Nightcall",
        "duration": 240000,
        "user": { "id": 9, "urn": "soundcloud:users:9", "username": "Uploader" },
        "enrichment": {
            "primary_artist": { "id": "ar-7", "name": "Kavinsky" },
            "album": { "id": "al-3", "title": "OutRun" }
        }
    });
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": track, "queue": [track] }),
        )
        .await;
    let tv = wait_slice(&fixture, UI_PLAYER_TRACK_KEY, "album populated", |v| {
        v["albumRoute"] == "/album/al-3" && v["albumTitle"] == "OutRun"
    })
    .await;
    assert_eq!(tv["artistRoute"], "/artist/ar-7");

    let bv = wait_slice(&fixture, UI_PLAYER_BLOCK_KEY, "block targets", |v| {
        v["targets"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    assert_eq!(bv["targets"][0]["id"], "ar-7");
    assert_eq!(bv["targets"][1]["id"], "9");

    fixture.host.set_surface("main", false);
    eventually("hidden", || {
        let app = app.clone();
        async move { !app.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(40)).await;
    let mut rx = store.bus().subscribe();
    let track2 = json!({
        "id": 78,
        "urn": "soundcloud:tracks:78",
        "title": "Odd Look",
        "duration": 200000,
        "user": { "id": 10, "urn": "soundcloud:users:10", "username": "Other" }
    });
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": track2, "queue": [track2] }),
        )
        .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    let mut published = Vec::new();
    while let Ok(msg) = rx.try_recv() {
        if let Change::Slice(s) = msg
            && matches!(s.key.as_ref(), UI_PLAYER_TRACK_KEY | UI_PLAYER_BLOCK_KEY)
        {
            published.push(s.key.as_ref().to_owned());
        }
    }
    assert!(published.is_empty());

    fixture.host.set_surface("main", true);
    wait_slice(&fixture, UI_PLAYER_BLOCK_KEY, "rebuilt on show", |v| {
        v["trackUrn"] == "soundcloud:tracks:78"
    })
    .await;
    drop(api);
}
