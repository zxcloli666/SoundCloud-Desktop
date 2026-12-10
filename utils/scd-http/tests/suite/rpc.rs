use crate::common;

use reqwest::StatusCode;
use serde_json::{Value, json};

#[tokio::test]
async fn app_info_answers_json() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let response = fixture.rpc(&cookie, "app.info", Value::Null).await;
    assert_eq!(response.status(), StatusCode::OK);
    let info: Value = response.json().await.unwrap();
    assert_eq!(info["version"], "1.2.3");
    assert_eq!(info["os"], std::env::consts::OS);
}

#[tokio::test]
async fn an_empty_body_is_null_args() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let response = fixture
        .client
        .post(format!("{}/rpc/window.is_fullscreen", fixture.base))
        .header("cookie", cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.json::<Value>().await.unwrap(), json!(true));
}

#[tokio::test]
async fn unknown_method_is_404_with_its_code() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let response = fixture.rpc(&cookie, "no.such", Value::Null).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        response.json::<Value>().await.unwrap()["code"],
        "unknown_method"
    );
}

#[tokio::test]
async fn wrong_args_are_400() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let response = fixture
        .rpc(
            &cookie,
            "window.set_fullscreen",
            json!({ "fullscreen": "yes" }),
        )
        .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(response.json::<Value>().await.unwrap()["code"], "bad_args");
}

#[tokio::test]
async fn a_body_that_is_not_json_is_400() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let response = fixture
        .client
        .post(format!("{}/rpc/app.info", fixture.base))
        .header("cookie", cookie)
        .body("{")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(response.json::<Value>().await.unwrap()["code"], "bad_args");
}

#[tokio::test]
async fn module_errors_are_422_with_their_own_code() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let port = fixture.rpc(&cookie, "window.close", Value::Null).await;
    assert_eq!(port.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body: Value = port.json().await.unwrap();
    assert_eq!(body, json!({ "code": "port", "message": "window is gone" }));
    let url = fixture
        .rpc(
            &cookie,
            "opener.open_url",
            json!({ "url": "file:///etc/passwd" }),
        )
        .await;
    assert_eq!(url.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(url.json::<Value>().await.unwrap()["code"], "bad_url");
}
