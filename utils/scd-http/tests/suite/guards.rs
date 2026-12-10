use crate::common;

use reqwest::StatusCode;
use serde_json::json;

#[tokio::test]
async fn wrong_host_is_forbidden_everywhere() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let token = fixture.issue_token();
    let wrong = [
        "evil.example".to_owned(),
        "evil.example:80".to_owned(),
        format!("evil.example:{}", fixture.port()),
        "127.0.0.1".to_owned(),
        "127.0.0.1:1".to_owned(),
        format!("127.0.0.1.evil.example:{}", fixture.port()),
    ];
    for host in wrong {
        let rpc = fixture
            .client
            .post(format!("{}/rpc/app.info", fixture.base))
            .header("cookie", &cookie)
            .header("host", &host)
            .send()
            .await
            .unwrap();
        assert_eq!(rpc.status(), StatusCode::FORBIDDEN, "rpc {host}");
        let auth = fixture
            .client
            .post(format!("{}/auth", fixture.base))
            .header("host", &host)
            .json(&json!({ "token": token }))
            .send()
            .await
            .unwrap();
        assert_eq!(auth.status(), StatusCode::FORBIDDEN, "auth {host}");
        assert!(auth.headers().get("set-cookie").is_none());
        let page = fixture
            .client
            .get(format!("{}/", fixture.base))
            .header("host", &host)
            .send()
            .await
            .unwrap();
        assert_eq!(page.status(), StatusCode::FORBIDDEN, "page {host}");
    }
}

#[tokio::test]
async fn wrong_origin_is_forbidden() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let token = fixture.issue_token();
    let port = fixture.port();
    let wrong = [
        "https://evil.example".to_owned(),
        "null".to_owned(),
        "http://127.0.0.1".to_owned(),
        format!("http://127.0.0.1:{}", port + 1),
        format!("https://127.0.0.1:{port}"),
        format!("http://evil.example:{port}"),
    ];
    for origin in wrong {
        let rpc = fixture
            .client
            .post(format!("{}/rpc/app.info", fixture.base))
            .header("cookie", &cookie)
            .header("origin", &origin)
            .send()
            .await
            .unwrap();
        assert_eq!(rpc.status(), StatusCode::FORBIDDEN, "rpc {origin}");
        let auth = fixture
            .client
            .post(format!("{}/auth", fixture.base))
            .header("origin", &origin)
            .json(&json!({ "token": token }))
            .send()
            .await
            .unwrap();
        assert_eq!(auth.status(), StatusCode::FORBIDDEN, "auth {origin}");
        let socket = fixture
            .try_socket(&cookie, Some(&origin))
            .await
            .unwrap_err();
        assert_eq!(
            common::status(&socket),
            StatusCode::FORBIDDEN,
            "ws {origin}"
        );
    }
}

#[tokio::test]
async fn own_host_and_origin_pass() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let port = fixture.port();
    for (host, origin) in [
        (
            format!("127.0.0.1:{port}"),
            format!("http://127.0.0.1:{port}"),
        ),
        (
            format!("localhost:{port}"),
            format!("http://localhost:{port}"),
        ),
    ] {
        let response = fixture
            .client
            .post(format!("{}/rpc/app.info", fixture.base))
            .header("cookie", &cookie)
            .header("host", &host)
            .header("origin", &origin)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{host} {origin}");
        let socket = fixture.try_socket(&cookie, Some(&origin)).await;
        assert!(socket.is_ok(), "ws {origin}");
    }
}

#[tokio::test]
async fn answers_carry_no_cors_headers() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let origin = format!("http://127.0.0.1:{}", fixture.port());
    let answers = [
        fixture
            .client
            .post(format!("{}/rpc/app.info", fixture.base))
            .header("cookie", &cookie)
            .header("origin", &origin)
            .send()
            .await
            .unwrap(),
        fixture
            .client
            .request(
                reqwest::Method::OPTIONS,
                format!("{}/rpc/app.info", fixture.base),
            )
            .header("origin", &origin)
            .header("access-control-request-method", "POST")
            .send()
            .await
            .unwrap(),
    ];
    for answer in answers {
        let cors = answer
            .headers()
            .keys()
            .filter(|name| name.as_str().starts_with("access-control-"))
            .count();
        assert_eq!(cors, 0);
    }
}

#[tokio::test]
async fn files_outside_the_api_are_read_only() {
    let fixture = common::fixture().await;
    let post = fixture
        .client
        .post(format!("{}/index.html", fixture.base))
        .send()
        .await
        .unwrap();
    assert_eq!(post.status(), StatusCode::METHOD_NOT_ALLOWED);
    let missing = fixture
        .client
        .get(format!("{}/assets/missing.js", fixture.base))
        .send()
        .await
        .unwrap();
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}
