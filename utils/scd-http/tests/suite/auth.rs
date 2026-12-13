use crate::common;

use std::time::Duration;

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
    let issued = fixture.issue_token();
    for token in ["", "nope", &"0".repeat(64), &format!("{issued}0")] {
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
    let token = fixture.issue_token();
    assert_eq!(token.len(), 64);
    let response = fixture.login_with(&token).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let cookie = response.headers()["set-cookie"].to_str().unwrap();
    assert!(cookie.contains("HttpOnly"), "{cookie}");
    assert!(cookie.contains("SameSite=Strict"), "{cookie}");
    assert!(cookie.contains("Path=/"), "{cookie}");
    let session = cookie.split(';').next().unwrap().split_once('=').unwrap().1;
    assert_eq!(session.len(), 64);
    assert_ne!(token, session);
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
async fn a_reused_token_is_unauthorized() {
    let fixture = common::fixture().await;
    let token = fixture.issue_token();
    let first = fixture.login_with(&token).await;
    assert_eq!(first.status(), StatusCode::NO_CONTENT);
    let second = fixture.login_with(&token).await;
    assert_eq!(second.status(), StatusCode::UNAUTHORIZED);
    assert!(second.headers().get("set-cookie").is_none());
}

#[tokio::test(start_paused = true)]
async fn an_expired_token_is_unauthorized() {
    let fixture = common::fixture().await;
    let fresh = fixture.issue_token();
    let expired = fixture.issue_token();
    tokio::time::advance(Duration::from_secs(119)).await;
    assert_eq!(
        fixture.login_with(&fresh).await.status(),
        StatusCode::NO_CONTENT
    );
    tokio::time::advance(Duration::from_secs(1)).await;
    let response = fixture.login_with(&expired).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert!(response.headers().get("set-cookie").is_none());
}

#[tokio::test]
async fn two_issued_urls_each_work_once() {
    let fixture = common::fixture().await;
    let first_url = fixture.server.issue_url();
    let second_url = fixture.server.issue_url();
    assert_ne!(first_url, second_url);
    let first = first_url.split_once("/#t=").unwrap().1;
    let second = second_url.split_once("/#t=").unwrap().1;

    assert_eq!(
        fixture.login_with(second).await.status(),
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        fixture.login_with(first).await.status(),
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        fixture.login_with(first).await.status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        fixture.login_with(second).await.status(),
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn issue_url_for_subpath_swaps_for_a_working_cookie() {
    let fixture = common::fixture().await;
    let url = fixture
        .server
        .issue_url_for("/settings", sc_app::Scope::Main);
    let prefix = format!("{}/settings#t=", fixture.base);
    let token = url.strip_prefix(&prefix).expect("settings url prefix");
    let login = fixture.login_with(token).await;
    assert_eq!(login.status(), StatusCode::NO_CONTENT);
    let cookie = login.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    let response = fixture.rpc(cookie, "app.info", Value::Null).await;
    assert_eq!(response.status(), StatusCode::OK);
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
