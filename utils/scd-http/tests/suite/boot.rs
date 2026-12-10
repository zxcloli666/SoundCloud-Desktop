use crate::common;

use reqwest::StatusCode;
use sc_app::Scope;
use scd_http::AUTH_HEADER;

#[tokio::test]
async fn unauthenticated_html_contains_no_boot_snapshot() {
    let fixture = common::fixture().await;
    let response = fixture
        .client
        .get(format!("{}/library/likes?surface=main", fixture.base))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.headers().get("set-cookie").is_none());
    let body = response.text().await.unwrap();
    assert!(!body.contains("id=\"scd-boot\""));
}

#[tokio::test]
async fn boot_header_mints_cookie_embeds_snapshot_and_consumes_token() {
    let fixture = common::fixture().await;
    let (url, token) = fixture.server.issue_boot_url("/library/likes", Scope::Main);
    let response = fixture
        .client
        .get(format!("{url}?surface=main"))
        .header(AUTH_HEADER, &token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let cookie = response
        .headers()
        .get("set-cookie")
        .expect("set-cookie present")
        .to_str()
        .unwrap()
        .to_owned();
    assert!(cookie.contains("HttpOnly"));
    assert!(cookie.contains("SameSite=Strict"));
    assert_eq!(
        response.headers()["cache-control"].to_str().unwrap(),
        "no-store"
    );
    let body = response.text().await.unwrap();
    assert!(body.contains("id=\"scd-boot\""));
    assert!(body.contains("rel=\"modulepreload\""));

    let replay = fixture
        .client
        .get(format!("{url}?surface=main"))
        .header(AUTH_HEADER, &token)
        .send()
        .await
        .unwrap();
    assert!(replay.headers().get("set-cookie").is_none());
    let replay_body = replay.text().await.unwrap();
    assert!(!replay_body.contains("id=\"scd-boot\""));

    let cookie_pair = cookie.split(';').next().unwrap();
    let reload = fixture
        .client
        .get(format!("{url}?surface=main"))
        .header("cookie", cookie_pair)
        .send()
        .await
        .unwrap();
    assert!(reload.headers().get("set-cookie").is_none());
    let reload_body = reload.text().await.unwrap();
    assert!(reload_body.contains("id=\"scd-boot\""));
}
