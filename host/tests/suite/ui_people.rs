use crate::common;
use crate::ui_people_support;

use std::sync::{Arc, Mutex};

use sc_api::testing::{Server, endpoints};
use scd_host::{
    UI_ARTIST_ALBUMS_KEY, UI_ARTIST_HERO_KEY, UI_ARTIST_PLAY_KEY, UI_ARTIST_RELATED_KEY,
    UI_ARTIST_SNIPPETS_KEY, UI_ARTIST_TABS_KEY, UI_ARTIST_TRACKS_KEY, UI_ARTIST_WAVE_KEY,
    UI_USER_CONNECTIONS_KEY, UI_USER_FOLLOW_KEY, UI_USER_HERO_KEY, UI_USER_TRACKS_KEY,
};
use serde_json::json;
use ui_people_support::{PeopleServer, handler, wait_slice};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn artist_and_user_slices_follow_stale_paging_and_error_states() {
    let state = Arc::new(Mutex::new(PeopleServer {
        followed: false,
        followers_count: 1000,
        stale_left: 0,
        fail_unfollow_429: true,
        aura_id: Some("magma".into()),
    }));
    let api = Server::start(handler(state.clone())).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
        setup.images_upstream = api_base.clone();
    })
    .await;
    let cookie = fixture.login().await;
    wait_slice(&fixture, "auth validated", sc_auth::SLICE_KEY, |v| {
        v["validated"] == true
    })
    .await;

    fixture
        .rpc(&cookie, "ui.artist_mount", json!({ "id": "11" }))
        .await;
    let hero = wait_slice(&fixture, "artist hero", UI_ARTIST_HERO_KEY, |v| {
        v["loaded"] == true && v["has_star"] == true
    })
    .await;
    assert_eq!(hero["name"], "Kavinsky");
    assert_eq!(hero["verified"], true);
    assert_eq!(hero["snippet_count"], 32);
    assert!(hero["bio_parts"].as_array().is_some_and(|a| a.len() >= 3));
    let tabs = wait_slice(&fixture, "artist tabs", UI_ARTIST_TABS_KEY, |v| {
        v["tabs"]
            .as_array()
            .is_some_and(|a| a.iter().any(|t| t["id"] == "snippets" && t["count"] == 32))
    })
    .await;
    assert!(tabs["tabs"].as_array().is_some());

    wait_slice(&fixture, "artist wave", UI_ARTIST_WAVE_KEY, |v| {
        v["clusters"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    fixture
        .rpc(&cookie, "ui.artist_play_wave", json!(null))
        .await;
    wait_slice(&fixture, "artist wave playing", UI_ARTIST_PLAY_KEY, |v| {
        v["wave_playing"] == true
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.artist_set_tracks_view",
            json!({ "view": "years" }),
        )
        .await;
    let tracks = wait_slice(&fixture, "artist years", UI_ARTIST_TRACKS_KEY, |v| {
        v["year_buckets"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    assert_eq!(tracks["year_buckets"][0]["year"], 2024);
    assert_eq!(tracks["wanted"].as_array().unwrap().len(), 1);

    fixture
        .rpc(&cookie, "ui.artist_set_tab", json!({ "tab": "snippets" }))
        .await;
    let snippets_p0 = wait_slice(
        &fixture,
        "artist snippets page 0",
        UI_ARTIST_SNIPPETS_KEY,
        |v| {
            v["sort"] == "popular"
                && v["more"] == true
                && v["tracks"].as_array().is_some_and(|a| a.len() == 30)
        },
    )
    .await;
    assert_eq!(snippets_p0["tracks"][0]["urn"], "soundcloud:tracks:500");
    assert_eq!(snippets_p0["tracks"][0]["release_year"], 2025);
    assert_eq!(snippets_p0["tracks"][0]["release_date"], "2025-04-12");

    fixture
        .rpc(&cookie, "ui.artist_load_more_snippets", json!(null))
        .await;
    let snippets_p1 = wait_slice(
        &fixture,
        "artist snippets page 1",
        UI_ARTIST_SNIPPETS_KEY,
        |v| v["more"] == false && v["tracks"].as_array().is_some_and(|a| a.len() == 32),
    )
    .await;
    assert_eq!(snippets_p1["tracks"][30]["urn"], "soundcloud:tracks:530");
    assert_eq!(snippets_p1["tracks"][31]["release_year"], 2024);

    fixture
        .rpc(
            &cookie,
            "ui.artist_set_tracks_sort",
            json!({ "sort": "recent" }),
        )
        .await;
    let snippets_recent = wait_slice(
        &fixture,
        "artist snippets recent",
        UI_ARTIST_SNIPPETS_KEY,
        |v| {
            v["sort"] == "recent"
                && v["tracks"].as_array().is_some_and(|a| {
                    a.first()
                        .is_some_and(|t| t["urn"] == "soundcloud:tracks:599")
                })
        },
    )
    .await;
    assert_eq!(snippets_recent["tracks"][0]["release_date"], "2026-03-10");

    fixture
        .rpc(&cookie, "ui.artist_set_tab", json!({ "tab": "albums" }))
        .await;
    let albums = wait_slice(&fixture, "artist albums", UI_ARTIST_ALBUMS_KEY, |v| {
        v["buckets"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    assert_eq!(albums["buckets"][0]["year"], 2022);

    let related = fixture
        .host
        .app()
        .store()
        .get(UI_ARTIST_RELATED_KEY)
        .unwrap();
    assert_eq!(related.value["items"][0]["id"], "12");

    fixture
        .rpc(&cookie, "ui.artist_toggle_pin", json!(null))
        .await;
    wait_slice(&fixture, "artist pinned", UI_ARTIST_HERO_KEY, |v| {
        v["is_pinned"] == true
    })
    .await;

    fixture
        .rpc(&cookie, "ui.artist_toggle_block", json!(null))
        .await;
    wait_slice(&fixture, "artist blocked", UI_ARTIST_HERO_KEY, |v| {
        v["is_blocked"] == true
    })
    .await;
    fixture
        .rpc(&cookie, "ui.artist_toggle_block", json!(null))
        .await;
    wait_slice(&fixture, "artist unblocked", UI_ARTIST_HERO_KEY, |v| {
        v["is_blocked"] == false
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.user_mount",
            json!({ "urn": "soundcloud:users:11" }),
        )
        .await;
    let uhero = wait_slice(&fixture, "user hero", UI_USER_HERO_KEY, |v| {
        v["loaded"] == true && v["has_star"] == true
    })
    .await;
    assert_eq!(uhero["username"], "Kavinsky");
    assert_eq!(uhero["location"], "Paris, FR");

    let popular = wait_slice(&fixture, "user popular", UI_USER_TRACKS_KEY, |v| {
        v["tracks"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    assert_eq!(popular["tracks"][0]["urn"], "soundcloud:tracks:402");

    fixture
        .rpc(&cookie, "ui.user_toggle_follow", json!(null))
        .await;
    let followed = wait_slice(&fixture, "user followed", UI_USER_FOLLOW_KEY, |v| {
        v["following"] == true && v["followers_count"] == 1001 && v["busy"] == false
    })
    .await;
    assert_eq!(followed["followers_count"], 1001);

    fixture
        .rpc(&cookie, "ui.user_retry", json!({ "scope": "profile" }))
        .await;
    tokio::time::sleep(std::time::Duration::from_millis(80)).await;
    let after_stale = fixture.host.app().store().get(UI_USER_FOLLOW_KEY).unwrap();
    assert_eq!(after_stale.value["followers_count"], 1001);

    fixture
        .rpc(&cookie, "ui.user_toggle_follow", json!(null))
        .await;
    let rolled = wait_slice(&fixture, "follow 429 rollback", UI_USER_FOLLOW_KEY, |v| {
        v["busy"] == false && v["following"] == true && v["followers_count"] == 1001
    })
    .await;
    assert_eq!(rolled["followers_count"], 1001);

    fixture
        .rpc(&cookie, "ui.user_set_tab", json!({ "tab": "followers" }))
        .await;
    wait_slice(&fixture, "followers p1", UI_USER_CONNECTIONS_KEY, |v| {
        v["users"].as_array().is_some_and(|a| a.len() == 2) && v["more"] == true
    })
    .await;
    fixture.rpc(&cookie, "ui.user_more", json!(null)).await;
    wait_slice(&fixture, "followers p2", UI_USER_CONNECTIONS_KEY, |v| {
        v["users"].as_array().is_some_and(|a| a.len() == 4) && v["more"] == false
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.user_mount",
            json!({ "urn": "soundcloud:users:404" }),
        )
        .await;
    wait_slice(&fixture, "user 404", UI_USER_HERO_KEY, |v| {
        v["error_kind"] == "not_found"
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.user_mount",
            json!({ "urn": "soundcloud:users:403" }),
        )
        .await;
    wait_slice(&fixture, "user 403", UI_USER_HERO_KEY, |v| {
        v["error_kind"] == "private"
    })
    .await;
}
