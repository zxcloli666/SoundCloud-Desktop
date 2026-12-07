mod common;
#[path = "rooms_support/mod.rs"]
mod rooms_support;
#[path = "chat_support/mod.rs"]
mod support;

use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{eventually, next_slice, slice, subscribe};
use rooms_support::{INVITE_CODE, point_api, rooms_server, store_slice};
use sc_auth::Auth;
use sc_chat::testkit::{ME, PEER};
use sc_chat_app::{Chat, STATUS_KEY};
use scd_host::{UI_ROUTE_KEY, UI_TOGETHER_SHELL_KEY};
use scd_themes::ThemesConfig;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use support::feed::{entry_of, post_from};
use support::{INC, Stack, TOKEN, conv, user};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const REV: &str = "07bf2870204de17e0246aa1e2fd66bb6c3f7879c";

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

async fn start_dist_server(conv_id: &str) -> (String, tokio::task::JoinHandle<()>) {
    let actions_a = json!([
        { "id": "open-track", "style": "primary", "label": { "en": "Track" }, "type": "route", "target": "page", "page": "track", "param": "soundcloud:tracks:42" },
        { "id": "open-setting", "style": "secondary", "label": { "en": "Network" }, "type": "route", "target": "setting", "category": "network", "focus": "proxy" },
        { "id": "open-theme", "style": "secondary", "label": { "en": "Theme" }, "type": "route", "target": "theme", "themeId": "midnight", "mode": "view" }
    ]);
    let actions_b = json!([
        { "id": "open-chat", "style": "secondary", "label": { "en": "Chat" }, "type": "route", "target": "chat", "chat": { "id": conv_id } },
        { "id": "open-rooms", "style": "ghost", "label": { "en": "Open rooms" }, "type": "route", "target": "room", "openList": true },
        { "id": "join-room", "style": "ghost", "label": { "en": "Join room" }, "type": "route", "target": "room", "code": INVITE_CODE }
    ]);
    let news_index = json!({
        "schema": 1, "generated": "2026-12-07T12:00:00Z", "rev": REV, "revoked": [],
        "items": [
            {
                "id": "nav-pack-a", "rev": REV, "hash": sha(b"nav-pack-a-v1"), "kind": "chat",
                "publishedAt": "2026-12-07T10:00:00Z", "priority": 0,
                "style": { "accent": "sky", "tone": "feature" },
                "text": { "en": { "title": "Nav pack A", "body": "Navigation actions A." } },
                "media": [], "actions": actions_a
            },
            {
                "id": "nav-pack-b", "rev": REV, "hash": sha(b"nav-pack-b-v1"), "kind": "chat",
                "publishedAt": "2026-12-07T10:01:00Z", "priority": 0,
                "style": { "accent": "sky", "tone": "feature" },
                "text": { "en": { "title": "Nav pack B", "body": "Navigation actions B." } },
                "media": [], "actions": actions_b
            }
        ]
    });
    let themes_index = json!({
        "schema": 1, "generated": "2026-12-07T12:00:00Z", "rev": REV, "themes": [], "revoked": []
    });
    let files = Arc::new(Mutex::new(HashMap::from([
        (
            "/refs/heads/news-dist/v1/index.json".to_owned(),
            serde_json::to_vec(&news_index).unwrap(),
        ),
        (
            "/refs/heads/themes-dist/v1/index.json".to_owned(),
            serde_json::to_vec(&themes_index).unwrap(),
        ),
    ])));
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let task = tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            let files = Arc::clone(&files);
            tokio::spawn(async move {
                let mut buf = [0u8; 2048];
                let n = stream.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let path = req
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("");
                let body = files.lock().unwrap().get(path).cloned();
                match body {
                    Some(bytes) => {
                        let head = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            bytes.len()
                        );
                        let _ = stream.write_all(head.as_bytes()).await;
                        let _ = stream.write_all(&bytes).await;
                    }
                    None => {
                        let _ = stream
                            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                            .await;
                    }
                }
            });
        }
    });
    (format!("http://127.0.0.1:{port}"), task)
}

async fn wait_route_nav(host: &scd_host::Host, expected_nav: u64) -> Value {
    eventually("ui.route reaches expected nav", || async {
        store_slice(host, UI_ROUTE_KEY)["nav"] == expected_nav
    })
    .await;
    store_slice(host, UI_ROUTE_KEY)
}

async fn act_news(fixture: &common::Fixture, cookie: &str, item_id: &str, action_id: &str) {
    let out = fixture
        .rpc(
            cookie,
            "news.act",
            json!({ "itemId": item_id, "actionId": action_id }),
        )
        .await;
    assert_eq!(out, json!({ "ok": true, "error": null }), "{action_id}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn tray_open_route_without_ws_sets_snapshot_and_page_set_route_keeps_nav() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;

    let initial = fixture
        .rpc(&cookie, "ui.set_route", json!({ "pathname": "/home" }))
        .await;
    assert_eq!(initial["pathname"], "/home");
    assert_eq!(initial["nav"], 0);

    fixture
        .rpc(
            &cookie,
            "tray.open_route",
            json!({ "route": "library/likes" }),
        )
        .await;

    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[UI_ROUTE_KEY]).await;
    let route = slice(&snapshot, UI_ROUTE_KEY);
    assert_eq!(route["pathname"], "/library/likes");
    assert_eq!(route["page"], "likes");
    assert_eq!(route["nav"], 1);

    fixture
        .rpc(
            &cookie,
            "tray.open_route",
            json!({ "route": "library/likes" }),
        )
        .await;
    let same = next_slice(&mut socket, UI_ROUTE_KEY).await;
    assert_eq!(same["pathname"], "/library/likes");
    assert_eq!(same["nav"], 2);

    let page_nav = fixture
        .rpc(&cookie, "ui.set_route", json!({ "pathname": "/discover" }))
        .await;
    assert_eq!(page_nav["pathname"], "/discover");
    assert_eq!(page_nav["nav"], 2);
    let pushed = next_slice(&mut socket, UI_ROUTE_KEY).await;
    assert_eq!(pushed["pathname"], "/discover");
    assert_eq!(pushed["nav"], 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn news_navigate_updates_ui_route_and_skips_rooms() {
    let stack = Stack::start().await;
    let first = conv(1);
    let conv_id = first.id;
    let conv_str = conv_id.to_string();
    let (dist_base, dist_task) = start_dist_server(&conv_str).await;
    let (rooms_api, _room_state, _gate) = rooms_server().await;
    let rooms_base = rooms_api.base.clone();
    let origin = stack.origin.base.clone();
    let pin = stack.origin.pin();
    let dist_for_host = dist_base.clone();

    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            point_api(setup, rooms_base);
            setup.chat.origin = Some(origin);
            setup.chat.pin = Some(pin);
            setup.news.raw_base = dist_for_host.clone();
            setup.themes = ThemesConfig::system()
                .with_raw_base(dist_for_host)
                .with_background_sync(false);
        },
    )
    .await;

    let chat = fixture.host.app().state::<Chat>().clone();
    stack.script(&chat, vec![first], vec![user(PEER, "Peer")]);
    fixture
        .host
        .app()
        .state::<Auth>()
        .set_session(TOKEN)
        .await
        .unwrap();
    eventually("chat ready", || async {
        store_slice(&fixture.host, STATUS_KEY)["phase"] == "ready"
            && store_slice(&fixture.host, STATUS_KEY)["user"] == ME
    })
    .await;
    stack.origin.feed.offer(sc_chat::testkit::fixtures::answer(
        2,
        INC,
        vec![entry_of(
            conv_id,
            3,
            vec![post_from(conv_id, 3, PEER, "hi")],
        )],
    ));
    chat.runtime().kick();
    stack.origin.feed.applied("initial chat applied").await;

    let cookie = fixture.login().await;
    fixture
        .rpc(&cookie, "news.refresh", json!({ "manual": true }))
        .await;
    fixture.host.set_surface("main", false);

    act_news(&fixture, &cookie, "nav-pack-a", "open-track").await;
    let r1 = wait_route_nav(&fixture.host, 1).await;
    assert_eq!(r1["pathname"], "/track/soundcloud%3Atracks%3A42");
    assert!(r1["settingsSection"].is_null());

    fixture.host.set_surface("main", true);
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[UI_ROUTE_KEY, UI_TOGETHER_SHELL_KEY]).await;
    assert_eq!(
        slice(&snapshot, UI_ROUTE_KEY)["pathname"],
        "/track/soundcloud%3Atracks%3A42"
    );
    assert_eq!(slice(&snapshot, UI_ROUTE_KEY)["nav"], 1);

    act_news(&fixture, &cookie, "nav-pack-a", "open-setting").await;
    let r2 = wait_route_nav(&fixture.host, 2).await;
    assert_eq!(r2["pathname"], "/settings");
    assert_eq!(r2["settingsSection"], "network");

    act_news(&fixture, &cookie, "nav-pack-a", "open-theme").await;
    let r3 = wait_route_nav(&fixture.host, 3).await;
    assert_eq!(r3["pathname"], "/settings");
    assert_eq!(r3["settingsSection"], "appearance");

    act_news(&fixture, &cookie, "nav-pack-b", "open-chat").await;
    let r4 = wait_route_nav(&fixture.host, 4).await;
    assert_eq!(r4["pathname"], format!("/chats/{conv_str}"));
    assert!(r4["settingsSection"].is_null());

    act_news(&fixture, &cookie, "nav-pack-b", "open-rooms").await;
    act_news(&fixture, &cookie, "nav-pack-b", "join-room").await;
    eventually("ui.together opens for room news action", || async {
        store_slice(&fixture.host, UI_TOGETHER_SHELL_KEY)["open"] == true
    })
    .await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    let after_rooms = store_slice(&fixture.host, UI_ROUTE_KEY);
    assert_eq!(after_rooms["pathname"], format!("/chats/{conv_str}"));
    assert_eq!(after_rooms["nav"], 4);

    dist_task.abort();
}
