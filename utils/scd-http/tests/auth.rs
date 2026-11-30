mod common;

use reqwest::StatusCode;
use serde_json::{Value, json};

#[tokio::test]
async fn rpc_without_cookie_is_unauthorized() {
    let fixture = common::fixture().await;
    let response = fixture
        .client
        .post(format!("{}/rpc/app.info", fixture.base))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn ws_without_cookie_is_unauthorized() {
    let fixture = common::fixture().await;
    let error = fixture.try_socket("", None).await.unwrap_err();
    assert_eq!(common::status(&error), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn bad_token_is_unauthorized_and_sets_no_cookie() {
    let fixture = common::fixture().await;
    for token in [
        "",
        "nope",
        &"0".repeat(64),
        &format!("{}0", fixture.server.token()),
    ] {
        let response = fixture.login_with(token).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{token}");
        assert!(response.headers().get("set-cookie").is_none());
    }
}

#[tokio::test]
async fn malformed_login_is_refused() {
    let fixture = common::fixture().await;
    let response = fixture
        .client
        .post(format!("{}/auth", fixture.base))
        .body("not json")
        .send()
        .await
        .unwrap();
    assert!(response.status().is_client_error());
}

#[tokio::test]
async fn good_token_sets_a_strict_http_only_cookie() {
    let fixture = common::fixture().await;
    let response = fixture.login_with(fixture.server.token()).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let cookie = response.headers()["set-cookie"].to_str().unwrap();
    assert!(cookie.contains("HttpOnly"), "{cookie}");
    assert!(cookie.contains("SameSite=Strict"), "{cookie}");
    assert!(cookie.contains("Path=/"), "{cookie}");
    let session = cookie.split(';').next().unwrap().split_once('=').unwrap().1;
    assert_eq!(session.len(), 64);
    assert!(!fixture.server.token().contains(session));
}

#[tokio::test]
async fn every_login_gets_its_own_session() {
    let fixture = common::fixture().await;
    let first = fixture.login().await;
    let second = fixture.login().await;
    assert_ne!(first, second);
    for cookie in [&first, &second] {
        let response = fixture.rpc(cookie, "app.info", Value::Null).await;
        assert_eq!(response.status(), StatusCode::OK);
    }
}

#[tokio::test]
async fn a_forged_cookie_is_unauthorized() {
    let fixture = common::fixture().await;
    let name = format!("scd_session_{}", fixture.port());
    for cookie in [
        format!("{name}={}", "a".repeat(64)),
        format!("{name}="),
        "other=1".to_owned(),
    ] {
        let response = fixture.rpc(&cookie, "app.info", json!(null)).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{cookie}");
    }
}
