use crate::common;

use reqwest::StatusCode;
use sc_app::Scope;
use serde_json::{Value, json};

use common::{next, send};

const ASKED: [&str; 6] = [
    "test.counter",
    "test.open",
    "item:",
    "test.ping",
    "test.news",
    "window.state",
];

fn slice_keys(snapshot: &Value) -> Vec<String> {
    snapshot["slices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|slice| slice["key"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn a_scoped_socket_never_gets_a_main_only_key() {
    let fixture = common::fixture().await;
    let cookie = fixture.login_scoped().await;
    let mut socket = fixture.socket(&cookie).await;
    fixture.items.set("1", 5);

    send(&mut socket, json!({ "type": "subscribe", "keys": ASKED })).await;
    let snapshot = next(&mut socket).await;
    assert_eq!(snapshot["keys"], json!(["test.open", "item:", "test.news"]));
    assert_eq!(slice_keys(&snapshot), ["item:1", "test.open"]);

    fixture.counter.set(9);
    fixture.ping.emit(&"private".to_owned());
    fixture.news.emit(&"public".to_owned());
    assert_eq!(
        next(&mut socket).await,
        json!({ "type": "event", "name": "test.news", "payload": "public" })
    );
    fixture.counter.set(10);
    fixture.open.set(3);
    let change = next(&mut socket).await;
    assert_eq!(
        (&change["key"], &change["value"]),
        (&json!("test.open"), &json!(3))
    );
}

#[tokio::test]
async fn a_scoped_client_calls_only_shared_methods() {
    let fixture = common::fixture().await;
    let cookie = fixture.login_scoped().await;
    let shared = fixture.rpc(&cookie, "test.look", Value::Null).await;
    assert_eq!(shared.status(), StatusCode::OK);
    assert_eq!(shared.json::<Value>().await.unwrap(), "shared");
    for method in ["app.info", "window.close", "no.such"] {
        let refused = fixture.rpc(&cookie, method, Value::Null).await;
        assert_eq!(refused.status(), StatusCode::FORBIDDEN, "{method}");
        assert_eq!(refused.json::<Value>().await.unwrap()["code"], "forbidden");
    }
    let upload = fixture
        .bytes(&cookie, "test.upload", vec![1u8; 4], &[])
        .await;
    assert_eq!(upload.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_scoped_client_fetches_only_shared_routes() {
    let fixture = common::fixture().await;
    let cookie = fixture.login_scoped().await;
    let shared = fixture.media(&cookie, "open/anything", None).await;
    assert_eq!(shared.status(), StatusCode::OK);
    assert_eq!(shared.text().await.unwrap(), "shared");
    for path in ["test/bytes", "test/clip.mp4", "nope/thing"] {
        let refused = fixture.media(&cookie, path, None).await;
        assert_eq!(refused.status(), StatusCode::FORBIDDEN, "{path}");
    }
}

#[tokio::test]
async fn the_main_client_sees_everything() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    fixture.items.set("1", 5);
    send(&mut socket, json!({ "type": "subscribe", "keys": ASKED })).await;
    let snapshot = next(&mut socket).await;
    assert_eq!(snapshot["keys"], json!(ASKED));
    assert_eq!(
        slice_keys(&snapshot),
        ["item:1", "test.counter", "test.open", "window.state"]
    );
    fixture.ping.emit(&"private".to_owned());
    assert_eq!(next(&mut socket).await["name"], "test.ping");
    for method in ["test.look", "app.info"] {
        let response = fixture.rpc(&cookie, method, Value::Null).await;
        assert_eq!(response.status(), StatusCode::OK, "{method}");
    }
    for path in ["test/bytes", "open/anything"] {
        let response = fixture.media(&cookie, path, None).await;
        assert_eq!(response.status(), StatusCode::OK, "{path}");
    }
}

#[tokio::test]
async fn a_scoped_cookie_cannot_become_main() {
    let fixture = common::fixture().await;
    let token = fixture.server.issue_token(Scope::Shared);
    let login = fixture.login_with(&token).await;
    assert_eq!(login.status(), StatusCode::NO_CONTENT);
    let scoped = login.headers()["set-cookie"].to_str().unwrap();
    let scoped = scoped.split(';').next().unwrap().to_owned();
    let session = scoped.split_once('=').unwrap().1.to_owned();

    for candidate in [&token, &session] {
        let again = fixture
            .client
            .post(format!("{}/auth", fixture.base))
            .header("cookie", &scoped)
            .json(&json!({ "token": candidate }))
            .send()
            .await
            .unwrap();
        assert_eq!(again.status(), StatusCode::UNAUTHORIZED);
        assert!(again.headers().get("set-cookie").is_none());
    }
    let main = fixture.login().await;
    assert_ne!(main, scoped);
    let still = fixture.rpc(&scoped, "app.info", Value::Null).await;
    assert_eq!(still.status(), StatusCode::FORBIDDEN);
    let window = fixture.media(&scoped, "test/bytes", None).await;
    assert_eq!(window.status(), StatusCode::FORBIDDEN);
    assert_eq!(
        fixture.rpc(&main, "app.info", Value::Null).await.status(),
        StatusCode::OK
    );
}
