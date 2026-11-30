mod common;

use reqwest::StatusCode;
use serde_json::json;

#[tokio::test]
async fn url_logs_in_and_calls_app_info() {
    let host = common::start().await;
    let url = host.issue_url();
    let (base, token) = url.split_once("/#t=").unwrap();
    let client = reqwest::Client::new();

    let login = client
        .post(format!("{base}/auth"))
        .json(&json!({ "token": token }))
        .send()
        .await
        .unwrap();
    assert_eq!(login.status(), StatusCode::NO_CONTENT);
    let cookie = login.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();

    let info: serde_json::Value = client
        .post(format!("{base}/rpc/app.info"))
        .header("cookie", cookie)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(info["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(info["os"], std::env::consts::OS);
}
