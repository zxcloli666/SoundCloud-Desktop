use crate::common;

use std::sync::{Arc, Mutex};

use common::eventually;
use sc_api::testing::{Reply, Server, endpoints};
use scd_host::{UI_ARTIST_WAVE_KEY, UI_HOME_SHELF_KEY};
use serde_json::{Value, json};

fn track(id: u64, title: &str, artist: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": 200_000,
        "user": { "id": 11, "urn": "soundcloud:users:11", "username": artist }
    })
}

async fn wait_slice(
    fixture: &common::Fixture,
    label: &str,
    key: &'static str,
    pred: impl Fn(&Value) -> bool + Copy,
) {
    eventually(label, || {
        let store = fixture.host.app().store().clone();
        async move { store.get(key).is_some_and(|v| pred(&v.value)) }
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn lyrics_visualizer_artist_wave_collapsed_and_home_shelf_open_drive_slices() {
    let likes_hits = Arc::new(Mutex::new(0usize));
    let hits = Arc::clone(&likes_hits);
    let api = Server::start(move |hit| {
        let path = hit.path.split('?').next().unwrap_or("");
        if path == "/me/likes/tracks" {
            *hits.lock().unwrap() += 1;
            return Reply::json(
                200,
                &json!({ "collection": [track(801, "Shelf Song", "A")], "has_more": false })
                    .to_string(),
            );
        }
        match path {
            "/me" => Reply::json(200, common::USER),
            "/me/subscription" => Reply::json(200, r#"{"premium":false}"#),
            "/artists/11" => Reply::json(
                200,
                &json!({ "id": "11", "name": "Kavinsky", "sc_accounts": [], "popular_tracks": [], "related_artists": [] })
                    .to_string(),
            ),
            "/recommendations/artist/11" => Reply::json(
                200,
                &json!({
                    "clusters": [{
                        "id": "wave",
                        "track_ids": [801],
                        "tracks": [track(801, "Shelf Song", "A")],
                        "neighbors": []
                    }]
                })
                .to_string(),
            ),
            _ => Reply::json(200, "{}"),
        }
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
    wait_slice(&fixture, "auth validated", sc_auth::SLICE_KEY, |v| {
        v["validated"] == true
    })
    .await;

    assert_eq!(
        fixture
            .host
            .app()
            .store()
            .get(sc_settings::SLICE_KEY)
            .unwrap()
            .value["lyrics_visualizer"],
        false
    );
    fixture
        .rpc(
            &cookie,
            "settings.patch",
            json!({ "lyrics_visualizer": true }),
        )
        .await;
    wait_slice(
        &fixture,
        "lyricsVisualizer true",
        sc_settings::SLICE_KEY,
        |v| v["lyrics_visualizer"] == true,
    )
    .await;

    fixture
        .rpc(&cookie, "ui.artist_mount", json!({ "id": "11" }))
        .await;
    wait_slice(&fixture, "artist wave loaded", UI_ARTIST_WAVE_KEY, |v| {
        v["collapsed"] == false && v["clusters"].as_array().is_some_and(|a| !a.is_empty())
    })
    .await;
    fixture
        .rpc(&cookie, "ui.artist_toggle_wave_collapsed", json!(null))
        .await;
    wait_slice(&fixture, "artist wave collapsed", UI_ARTIST_WAVE_KEY, |v| {
        v["collapsed"] == true
    })
    .await;
    assert_eq!(
        fixture
            .host
            .app()
            .store()
            .get(scd_settings::SLICE_KEY)
            .unwrap()
            .value["artist_wave_collapsed"],
        true
    );
    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "artist_wave_collapsed": false }),
        )
        .await;
    wait_slice(&fixture, "artist wave expanded", UI_ARTIST_WAVE_KEY, |v| {
        v["collapsed"] == false
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "home_shelf_open": false }),
        )
        .await;
    fixture
        .rpc(&cookie, "ui.home_mount", json!({ "mounted": true }))
        .await;
    wait_slice(&fixture, "home shelf closed", UI_HOME_SHELF_KEY, |v| {
        v["open"] == false
    })
    .await;
    assert_eq!(*likes_hits.lock().unwrap(), 0);

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "home_shelf_open": true }),
        )
        .await;
    wait_slice(
        &fixture,
        "home shelf opened and loaded",
        UI_HOME_SHELF_KEY,
        |v| v["open"] == true && v["items"].as_array().is_some_and(|a| a.len() == 1),
    )
    .await;
    assert!(*likes_hits.lock().unwrap() >= 1);
    drop(api);
}
