use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use scd_host::{
    UI_USER_CONNECTIONS_KEY, UI_USER_HERO_KEY, UI_USER_MY_MUSIC_KEY, UI_USER_PLAYLISTS_KEY,
    UI_USER_TABS_KEY, UI_USER_TRACKS_KEY,
};
use serde_json::{Value, json};

#[derive(Default)]
struct ProfileState {
    aura_id: String,
    custom_hex: Option<String>,
    aura_puts: Vec<Value>,
}

fn track(id: u64, title: &str, genre: &str, plays: u64) -> Value {
    json!({
        "id": id, "urn": format!("soundcloud:tracks:{id}"), "title": title, "genre": genre,
        "duration": 200_000, "playback_count": plays,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" }
    })
}

fn playlist(id: u64, title: &str) -> Value {
    json!({
        "id": id, "urn": format!("soundcloud:playlists:{id}"), "title": title,
        "track_count": 3, "sharing": "public",
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" }
    })
}

fn profile_handler(state: &Arc<Mutex<ProfileState>>, hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    let body = match (hit.method.as_str(), path) {
        ("GET", "/me") | ("GET", "/users/soundcloud%3Ausers%3A7") => json!({
            "id": 7, "urn": "soundcloud:users:7", "username": "fixture",
            "full_name": "Fixture Owner", "followers_count": 40, "followings_count": 2,
            "track_count": 2, "playlist_count": 2, "public_favorites_count": 2
        }),
        ("GET", "/me/subscription") | ("GET", "/users/soundcloud%3Ausers%3A7/subscription") => {
            json!({ "premium": true, "starSince": 1_600_000_000 })
        }
        ("GET", "/api/me/subscription") => json!({
            "api": 2, "premium": true, "premium_until": 1_896_000_000,
            "star_since": 1_600_000_000, "last_ended_at": Value::Null,
            "sources": [], "renewal": Value::Null, "discord": Value::Null,
            "trial": { "available": false, "days": 3, "methods": [], "reason": Value::Null, "active": Value::Null }
        }),
        ("GET", "/users/soundcloud%3Ausers%3A7/web-profiles") => json!([{
            "id": 1, "kind": "web-profile", "service": "github",
            "title": "GitHub", "url": "https://github.com/fixture"
        }]),
        ("GET", "/users/soundcloud%3Ausers%3A7/aura") => {
            let st = state.lock().unwrap();
            json!({ "aura_id": st.aura_id, "custom_hex": st.custom_hex })
        }
        ("PUT", "/me/aura") => {
            let body: Value = serde_json::from_str(&hit.body).unwrap_or_default();
            let mut st = state.lock().unwrap();
            st.aura_puts.push(body.clone());
            st.aura_id = body["aura_id"].as_str().unwrap_or("aurora").to_owned();
            st.custom_hex = body["custom_hex"].as_str().map(ToOwned::to_owned);
            return Reply::json(200, &hit.body);
        }
        ("GET", "/me/likes/tracks") | ("GET", "/users/soundcloud%3Ausers%3A7/likes/tracks") => {
            json!({
                "collection": [track(801, "Liked Synth", "Synthwave", 4000), track(802, "Liked Ambient", "Ambient", 2000)],
                "has_more": false
            })
        }
        ("GET", "/users/soundcloud%3Ausers%3A7/tracks") => json!({
            "collection": [track(811, "Own Cut A", "Synthwave", 1000), track(812, "Own Cut B", "House", 3000)],
            "has_more": false
        }),
        ("GET", "/users/soundcloud%3Ausers%3A7/playlists") => json!({
            "collection": [playlist(821, "Night Mix"), playlist(822, "Morning Tape")],
            "has_more": false
        }),
        ("GET", "/users/soundcloud%3Ausers%3A7/followings") => json!({
            "collection": [{ "id": 99, "urn": "soundcloud:users:99", "username": "FollowedPeer", "followers_count": 300 }],
            "has_more": false
        }),
        ("GET", "/search/db/tracks") => {
            json!({ "collection": [track(812, "Own Cut B", "House", 3000)], "has_more": false })
        }
        ("GET", "/search/db/playlists") => {
            json!({ "collection": [playlist(822, "Morning Tape")], "has_more": false })
        }
        _ => json!({}),
    };
    Reply::json(200, &body.to_string())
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
async fn own_user_profile_my_music_web_profiles_aura_tabs_and_inline_search() {
    let state = Arc::new(Mutex::new(ProfileState {
        aura_id: "aurora".into(),
        ..ProfileState::default()
    }));
    let api_state = Arc::clone(&state);
    let api = Server::start(move |hit| profile_handler(&api_state, hit)).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
        setup.pay.base = api_base.clone();
        setup.library_timing.aura_debounce = Duration::from_millis(10);
    })
    .await;
    let cookie = fixture.login().await;
    wait_slice(&fixture, "auth validated", sc_auth::SLICE_KEY, |v| {
        v["validated"] == true
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.user_mount",
            json!({ "urn": "soundcloud:users:7" }),
        )
        .await;

    let hero = wait_slice(&fixture, "own hero loaded", UI_USER_HERO_KEY, |v| {
        v["loaded"] == true
            && v["is_own_profile"] == true
            && v["has_star"] == true
            && v["web_profiles"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;
    assert!(hero["star_tier"].as_u64().unwrap_or(0) >= 1);
    assert_eq!(hero["web_profiles"][0]["service"], "github");
    assert!(!hero["aura_presets"].as_array().unwrap().is_empty());

    wait_slice(&fixture, "my music", UI_USER_MY_MUSIC_KEY, |v| {
        v["visible"] == true && v["soundprint"]["has_data"] == true
    })
    .await;
    fixture
        .rpc(
            &cookie,
            "ui.user_set_soundprint_genre",
            json!({ "genre": "Synthwave" }),
        )
        .await;
    wait_slice(&fixture, "genre set", UI_USER_MY_MUSIC_KEY, |v| {
        v["selected_genre"] == "Synthwave"
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.user_set_aura",
            json!({ "aura_id": "custom", "custom_hex": "#33ccff" }),
        )
        .await;
    wait_slice(&fixture, "custom aura", UI_USER_HERO_KEY, |v| {
        v["aura"]["id"] == "custom" && v["custom_hex"] == "#33ccff"
    })
    .await;
    assert!(
        state
            .lock()
            .unwrap()
            .aura_puts
            .iter()
            .any(|p| p["aura_id"] == "custom" && p["custom_hex"] == "#33ccff")
    );

    fixture
        .rpc(&cookie, "ui.user_set_tab", json!({ "tab": "tracks" }))
        .await;
    wait_slice(&fixture, "tracks tab", UI_USER_TRACKS_KEY, |v| {
        v["tab"] == "tracks" && v["tracks"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    fixture
        .rpc(&cookie, "ui.user_set_query", json!({ "query": "Cut B" }))
        .await;
    wait_slice(&fixture, "track search", UI_USER_TRACKS_KEY, |v| {
        v["searching"] == true
            && v["tracks"]
                .as_array()
                .is_some_and(|a| a.len() == 1 && a[0]["urn"] == "soundcloud:tracks:812")
    })
    .await;

    fixture
        .rpc(&cookie, "ui.user_set_tab", json!({ "tab": "playlists" }))
        .await;
    wait_slice(&fixture, "playlists tab", UI_USER_PLAYLISTS_KEY, |v| {
        v["items"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    fixture
        .rpc(&cookie, "ui.user_set_query", json!({ "query": "Morning" }))
        .await;
    wait_slice(&fixture, "playlist search", UI_USER_PLAYLISTS_KEY, |v| {
        v["searching"] == true
            && v["items"]
                .as_array()
                .is_some_and(|a| a.len() == 1 && a[0]["title"] == "Morning Tape")
    })
    .await;
    assert_eq!(
        fixture
            .host
            .app()
            .store()
            .get(UI_USER_TABS_KEY)
            .unwrap()
            .value["searching"],
        true
    );

    fixture
        .rpc(&cookie, "ui.user_set_tab", json!({ "tab": "likes" }))
        .await;
    wait_slice(&fixture, "likes tab", UI_USER_TRACKS_KEY, |v| {
        v["tab"] == "likes" && v["tracks"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;

    fixture
        .rpc(&cookie, "ui.user_set_tab", json!({ "tab": "following" }))
        .await;
    wait_slice(&fixture, "following tab", UI_USER_CONNECTIONS_KEY, |v| {
        v["mode"] == "following"
            && v["users"]
                .as_array()
                .is_some_and(|a| a.len() == 1 && a[0]["username"] == "FollowedPeer")
    })
    .await;
    drop(api);
}
