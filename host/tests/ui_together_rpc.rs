mod common;
#[path = "rooms_support/mod.rs"]
mod rooms_support;

use reqwest::StatusCode;
use sc_api::testing::{Hit, Reply, Server};
use sc_auth::Auth;
use sc_chat::ChatPhase;
use sc_chat_app::{ChatState, STATUS_KEY as CHAT_STATUS_KEY};
use scd_host::{UI_TOGETHER_LIVE_KEY, UI_TOGETHER_OPEN_KEY};
use serde_json::{Value, json};

use common::{FAKE_TOKEN, eventually};
use rooms_support::{CREATED_AT, INVITE_CODE, guest_view, host_view, point_api, store_slice};

async fn sign_in(host: &scd_host::Host) {
    let app = host.app();
    app.state::<Auth>().set_session(FAKE_TOKEN).await.unwrap();
    eventually("signed in", || async {
        app.state::<Auth>().session().user.is_some()
    })
    .await;
}

async fn rpc_error_code(
    fixture: &common::Fixture,
    cookie: &str,
    method: &str,
    args: Value,
) -> String {
    let response = fixture
        .client
        .post(format!("{}/rpc/{method}", fixture.base))
        .header("cookie", cookie)
        .json(&args)
        .send()
        .await
        .unwrap();
    assert_ne!(response.status(), StatusCode::OK, "{method} should fail");
    let body: Value = response.json().await.unwrap();
    body["code"]
        .as_str()
        .or_else(|| body["error"]["code"].as_str())
        .unwrap_or_else(|| panic!("missing error code in {body}"))
        .to_owned()
}

async fn error_rooms_server() -> Server {
    Server::start(move |hit: &Hit| {
        let path = hit.path.split('?').next().unwrap_or("");
        match (hit.method.as_str(), path) {
            ("GET", "/me") => Reply::json(200, common::USER),
            ("GET", "/me/subscription") => Reply::json(200, r#"{"premium":false}"#),
            ("GET", "/rooms/public") => Reply::json(
                200,
                &json!({
                    "collection": [
                        {
                            "hostId": "99",
                            "title": "Neon Room",
                            "hostName": "dj",
                            "status": "playing",
                            "listeners": 4,
                            "capacity": 25,
                            "full": false,
                            "starHost": true,
                            "cover": {
                                "url": "https://i1.sndcdn.com/artworks-neon-t200x200.jpg",
                                "accent": 5
                            },
                            "createdAt": CREATED_AT
                        },
                        {
                            "hostId": "100",
                            "title": "Overflow Accent",
                            "hostName": "dj2",
                            "status": "playing",
                            "listeners": 2,
                            "capacity": 25,
                            "full": false,
                            "starHost": true,
                            "cover": {
                                "url": "https://i1.sndcdn.com/artworks-over-t200x200.jpg",
                                "accent": 99
                            },
                            "createdAt": CREATED_AT - 10
                        }
                    ]
                })
                .to_string(),
            ),
            ("POST", "/rooms") => Reply::json(200, &host_view(false, 1)),
            ("POST", "/rooms/FULL99/members") => Reply::json(409, r#"{"error":"full"}"#),
            ("POST", "/rooms/RATE99/members") => Reply::json(429, r#"{"error":"request_limit"}"#),
            ("POST", "/rooms/DEAD99/members") => Reply::json(404, r#"{"error":"not_found"}"#),
            ("POST", "/rooms/BANS99/members") => Reply::json(403, r#"{"code":"room_banned"}"#),
            ("POST", p) if p == format!("/rooms/{INVITE_CODE}/members") => {
                Reply::json(200, &guest_view(INVITE_CODE))
            }
            ("GET", p) if p == format!("/rooms/{INVITE_CODE}") => {
                Reply::json(200, &guest_view(INVITE_CODE))
            }
            ("DELETE", p) if p.starts_with("/rooms/") && p.ends_with("/members/me") => {
                Reply::json(200, "{}")
            }
            _ => Reply::json(200, "{}"),
        }
    })
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn together_join_code_returns_exact_serde_error_codes() {
    let server = error_rooms_server().await;
    let base = server.base.clone();
    let fixture = common::start_custom(|_| {}, move |setup| point_api(setup, base)).await;
    sign_in(&fixture.host).await;
    let cookie = fixture.login().await;

    assert_eq!(
        rpc_error_code(
            &fixture,
            &cookie,
            "ui.together_join_code",
            json!({ "input": "FULL99" }),
        )
        .await,
        "full"
    );
    assert_eq!(
        rpc_error_code(
            &fixture,
            &cookie,
            "ui.together_join_code",
            json!({ "input": "RATE99" }),
        )
        .await,
        "request_limit"
    );
    assert_eq!(
        rpc_error_code(
            &fixture,
            &cookie,
            "ui.together_join_code",
            json!({ "input": "DEAD99" }),
        )
        .await,
        "not_found"
    );
    assert_eq!(
        rpc_error_code(
            &fixture,
            &cookie,
            "ui.together_join_code",
            json!({ "input": "BANS99" }),
        )
        .await,
        "banned"
    );
    assert_eq!(
        rpc_error_code(
            &fixture,
            &cookie,
            "ui.together_join_code",
            json!({ "input": "BAD" }),
        )
        .await,
        "invalid_code"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn together_parse_and_join_pasted_invite_link_and_bare_code() {
    let server = error_rooms_server().await;
    let base = server.base.clone();
    let fixture = common::start_custom(|_| {}, move |setup| point_api(setup, base)).await;
    sign_in(&fixture.host).await;
    let cookie = fixture.login().await;

    let from_link = fixture
        .rpc(
            &cookie,
            "ui.together_parse_code",
            json!({ "input": "scd://invite?token=k7m2qx&from=chat" }),
        )
        .await;
    assert_eq!(from_link, INVITE_CODE);

    let from_bare = fixture
        .rpc(
            &cookie,
            "ui.together_parse_code",
            json!({ "input": "  k7m-2qx  " }),
        )
        .await;
    assert_eq!(from_bare, INVITE_CODE);

    let junk = fixture
        .rpc(
            &cookie,
            "ui.together_parse_code",
            json!({ "input": "hello world" }),
        )
        .await;
    assert_eq!(junk, Value::Null);

    let joined_link = fixture
        .rpc(
            &cookie,
            "ui.together_join_code",
            json!({ "input": "scd://invite?token=k7m2qx" }),
        )
        .await;
    assert_eq!(joined_link["code"], INVITE_CODE);

    fixture.rpc(&cookie, "rooms.leave", json!(null)).await;
    eventually("left after link join", || async {
        store_slice(&fixture.host, UI_TOGETHER_LIVE_KEY)["active"] == false
    })
    .await;

    let joined_bare = fixture
        .rpc(
            &cookie,
            "ui.together_join_code",
            json!({ "input": "  k7m-2qx  " }),
        )
        .await;
    assert_eq!(joined_bare["code"], INVITE_CODE);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn together_cover_accent_index_and_typed_chat_status() {
    let server = error_rooms_server().await;
    let base = server.base.clone();
    let fixture = common::start_custom(|_| {}, move |setup| point_api(setup, base)).await;
    sign_in(&fixture.host).await;
    let cookie = fixture.login().await;

    fixture.rpc(&cookie, "rooms.open_list", json!(null)).await;
    eventually("open rooms carry numeric coverAccent", || async {
        let open = store_slice(&fixture.host, UI_TOGETHER_OPEN_KEY);
        open["rooms"].as_array().is_some_and(|r| r.len() == 2)
    })
    .await;
    let open = store_slice(&fixture.host, UI_TOGETHER_OPEN_KEY);
    assert_eq!(open["rooms"][0]["coverAccent"], 5);
    assert_eq!(open["rooms"][1]["coverAccent"], 0);

    fixture
        .rpc(
            &cookie,
            "rooms.create",
            json!({ "public": false, "title": "Typed Chat Check" }),
        )
        .await;
    eventually("live view active", || async {
        store_slice(&fixture.host, UI_TOGETHER_LIVE_KEY)["active"] == true
    })
    .await;
    let chat: ChatState = serde_json::from_value(store_slice(&fixture.host, CHAT_STATUS_KEY))
        .expect("chat.status deserializes as typed ChatState");
    assert_eq!(
        store_slice(&fixture.host, UI_TOGETHER_LIVE_KEY)["moderationEnabled"],
        chat.phase != ChatPhase::Off
    );
}
