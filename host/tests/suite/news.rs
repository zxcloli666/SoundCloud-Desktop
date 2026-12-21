use std::time::Duration;

use crate::common;
#[path = "news_support/mod.rs"]
mod support;

use common::{next, next_slice, slice, subscribe};
use reqwest::{Client, StatusCode};
use sc_api::testing::Server;
use sc_news::{
    ANNOUNCEMENT_KEY, BANNER_KEY, CHANNEL_KEY, FEED_KEY, NAVIGATE_EVENT, NEWS_MEDIA_ROUTE,
    NEWS_MEDIA_URL_PREFIX,
};
use scd_host::UI_ROUTE_KEY;
use scd_opener::{OpenAction, SLICE_KEY as OPENER_OFFER_KEY};
use serde_json::{Value, json};
use support::{WEBP_BYTES, login_cookie, rpc_call, start_host_in, start_news_server};
use tempfile::TempDir;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn host_news_serves_slices_media_and_link_confirm_over_http_and_ws() {
    let (news_base, webp_sha, server_task) = start_news_server().await;
    let fixture = common::start_custom(
        |_| {},
        |setup| {
            setup.news.raw_base = news_base.clone();
            setup.news.startup_delay = Duration::from_secs(3600);
        },
    )
    .await;

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(
        &mut socket,
        &[
            CHANNEL_KEY,
            FEED_KEY,
            ANNOUNCEMENT_KEY,
            BANNER_KEY,
            OPENER_OFFER_KEY,
            NAVIGATE_EVENT,
            UI_ROUTE_KEY,
        ],
    )
    .await;
    assert_eq!(slice(&snapshot, CHANNEL_KEY)["status"], "idle");
    assert_eq!(slice(&snapshot, FEED_KEY)["items"], json!([]));

    fixture
        .rpc(&cookie, "news.refresh", json!({ "manual": true }))
        .await;

    let expected_media = format!("{NEWS_MEDIA_URL_PREFIX}{webp_sha}.webp");
    let mut saw_channel = false;
    let mut saw_feed = false;
    let mut saw_announce_media = false;
    let mut saw_banner = false;
    while !(saw_channel && saw_feed && saw_announce_media && saw_banner) {
        let msg = next(&mut socket).await;
        if msg["type"] != "slice" {
            continue;
        }
        match msg["key"].as_str() {
            Some(CHANNEL_KEY) if msg["value"]["status"] == "ready" => {
                assert_eq!(msg["value"]["unread"], 2);
                assert_eq!(msg["value"]["total"], 2);
                saw_channel = true;
            }
            Some(FEED_KEY)
                if msg["value"]["items"]
                    .as_array()
                    .is_some_and(|a| a.len() == 2) =>
            {
                saw_feed = true;
            }
            Some(ANNOUNCEMENT_KEY)
                if msg["value"]["item"]["media"][0]["url"].as_str()
                    == Some(expected_media.as_str()) =>
            {
                saw_announce_media = true;
            }
            Some(BANNER_KEY) if msg["value"]["item"]["id"] == "outage-banner" => {
                saw_banner = true;
            }
            _ => {}
        }
    }
    assert_eq!(fixture.host.badge().state().count, 0);
    let chat_badge = fixture
        .host
        .app()
        .snapshot(&[sc_chat_app::BADGE_KEY.to_owned()]);
    assert_eq!(chat_badge.slices[0].value["count"], 0);
    assert_eq!(chat_badge.slices[0].value["unread"], 0);

    let media_url = format!("{}/m/{NEWS_MEDIA_ROUTE}/{webp_sha}.webp", fixture.base);
    let anon = fixture.client.get(&media_url).send().await.unwrap();
    assert_eq!(anon.status(), StatusCode::UNAUTHORIZED);

    let media_resp = fixture
        .client
        .get(&media_url)
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(media_resp.status(), StatusCode::OK);
    assert_eq!(media_resp.headers()["content-type"], "image/webp");
    assert_eq!(media_resp.headers()["x-content-type-options"], "nosniff");
    let csp = media_resp.headers()["content-security-policy"]
        .to_str()
        .unwrap();
    assert!(csp.contains("sandbox"), "{csp}");
    assert_eq!(media_resp.bytes().await.unwrap().as_ref(), WEBP_BYTES);

    let act_link = fixture
        .rpc(
            &cookie,
            "news.act",
            json!({ "item_id": "outage-banner", "action_id": "join-discord" }),
        )
        .await;
    assert_eq!(act_link, json!({ "ok": true, "error": null }));

    let offer = next_slice(&mut socket, OPENER_OFFER_KEY).await;
    assert_eq!(offer["url"], "https://discord.gg/xQcGBP8fGG");
    assert!(fixture.opened.lock().unwrap().is_empty());

    fixture
        .rpc(&cookie, "opener.answer", json!({ "open": true }))
        .await;
    let cleared = next_slice(&mut socket, OPENER_OFFER_KEY).await;
    assert_eq!(cleared["url"], Value::Null);
    assert_eq!(
        *fixture.opened.lock().unwrap(),
        vec![OpenAction::OpenUrl(
            "https://discord.gg/xQcGBP8fGG".to_owned()
        )]
    );

    let act_route = fixture
        .rpc(
            &cookie,
            "news.act",
            json!({ "item_id": "chat-update", "action_id": "open-home" }),
        )
        .await;
    assert_eq!(act_route, json!({ "ok": true, "error": null }));
    let mut saw_event = false;
    let mut saw_route = false;
    while !(saw_event && saw_route) {
        let msg = next(&mut socket).await;
        if msg["type"] == "event" && msg["name"] == NAVIGATE_EVENT {
            assert_eq!(
                msg["payload"],
                json!({ "kind": "page", "page": "home", "id": null })
            );
            saw_event = true;
        } else if msg["type"] == "slice" && msg["key"] == UI_ROUTE_KEY {
            assert_eq!(msg["value"]["pathname"], "/home");
            assert_eq!(msg["value"]["nav"], 1);
            saw_route = true;
        }
    }

    server_task.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn news_mark_read_and_dismiss_persist_across_host_restart() {
    let dir = TempDir::new().unwrap();
    let (news_base, _, server_task) = start_news_server().await;
    let client = Client::new();

    {
        let first = start_host_in(dir.path(), &news_base).await;
        let cookie = login_cookie(&client, &first.host, &first.base).await;
        rpc_call(
            &client,
            &first.base,
            &cookie,
            "news.refresh",
            json!({ "manual": true }),
        )
        .await;
        assert_eq!(first.host.news().channel().unread, 2);
        assert!(first.host.news().announcement().item.is_some());
        assert!(first.host.news().banner().item.is_some());

        rpc_call(&client, &first.base, &cookie, "news.mark_read", json!({})).await;
        rpc_call(
            &client,
            &first.base,
            &cookie,
            "news.dismiss",
            json!({ "id": "launch-hero" }),
        )
        .await;
        rpc_call(
            &client,
            &first.base,
            &cookie,
            "news.dismiss",
            json!({ "id": "outage-banner" }),
        )
        .await;
        first.host.news().flush().await.unwrap();
        assert_eq!(first.host.news().channel().unread, 0);
        assert!(first.host.news().announcement().item.is_none());
        assert!(first.host.news().banner().item.is_none());
    }

    server_task.abort();
    let dead_base = Server::closed().await;
    {
        let second = start_host_in(dir.path(), &dead_base).await;
        assert_eq!(second.host.news().channel().unread, 0);
        assert_eq!(second.host.news().channel().total, 2);
        assert!(second.host.news().feed().items.iter().all(|item| item.read));
        assert!(second.host.news().announcement().item.is_none());
        assert!(second.host.news().banner().item.is_none());
    }
}
