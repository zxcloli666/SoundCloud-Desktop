use std::time::Duration;

use sc_api::testing::{Reply, Server, app_builder, endpoints, net};
use sc_api::{Api, Call, SUBSCRIPTION_PATH};
use sc_store::Store;

use super::{BOOT_TIMEOUT, Check, subscription_call};
use crate::register;

#[test]
fn refresh_query_is_sent_only_for_suspect_and_fresh_checks() {
    let boot = subscription_call(Check::Boot);
    assert_eq!(boot.path, SUBSCRIPTION_PATH);
    assert!(boot.query.is_empty());
    assert_eq!(boot.timeout, Some(BOOT_TIMEOUT));

    let poll = subscription_call(Check::Poll);
    assert_eq!(poll.path, SUBSCRIPTION_PATH);
    assert!(poll.query.is_empty());
    assert_eq!(poll.timeout, None);

    let suspect = subscription_call(Check::Suspect);
    assert_eq!(suspect.path, SUBSCRIPTION_PATH);
    assert_eq!(suspect.query, vec![("refresh".into(), "1".into())]);
    assert_eq!(suspect.timeout, None);

    let fresh = subscription_call(Check::Fresh);
    assert_eq!(fresh.path, SUBSCRIPTION_PATH);
    assert_eq!(fresh.query, vec![("refresh".into(), "1".into())]);
    assert_eq!(fresh.timeout, None);
}

#[tokio::test]
async fn premium_suspect_after_cooldown_sends_refresh_query() {
    let dir = tempfile::tempdir().unwrap();
    let main = Server::start(|hit| match hit.path.as_str() {
        "/me" => Reply::json(
            200,
            r#"{"id":7,"urn":"soundcloud:users:7","username":"loli"}"#,
        ),
        "/me/subscription" => Reply::json(200, r#"{"premium":true}"#),
        "/me/subscription?refresh=1" => Reply::json(200, r#"{"premium":false}"#),
        _ => Reply::json(200, "{}"),
    })
    .await;
    let star = Server::start(|hit| match hit.path.as_str() {
        "/tracks" => Reply::json(403, r#"{"error":"star_required"}"#),
        _ => Reply::json(200, "{}"),
    })
    .await;
    let status = Server::closed().await;
    let api = Api::new(net(dir.path()), endpoints(&main.base, &star.base, &status));
    let store = Store::new(dir.path().join("state"), tokio::runtime::Handle::current())
        .with_throttle(Duration::from_millis(20));
    let mut builder = app_builder(dir.path());
    let auth = register(&mut builder, &store, &api).unwrap();
    let _app = builder.build();

    auth.set_session("t").await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while !auth.premium() || auth.state().premium_busy {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();

    auth.state().premium_at = None;
    let _ = api.call::<serde_json::Value>(Call::get("/tracks")).await;
    tokio::time::timeout(Duration::from_secs(5), async {
        while auth.premium() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();

    let paths: Vec<String> = main
        .hits()
        .into_iter()
        .filter(|h| h.path.starts_with(SUBSCRIPTION_PATH))
        .map(|h| h.path)
        .collect();
    assert_eq!(paths, ["/me/subscription", "/me/subscription?refresh=1"]);
}
