mod common;
#[path = "chat_support/mod.rs"]
mod support;

use std::fs;
use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_auth::Auth;
use sc_chat::testkit::{ME, PEER};
use sc_chat_app::{Chat, OPEN_EVENT, STATUS_KEY};
use sc_library::RELEASES_OPEN_EVENT;
use sc_notify::Notifier;
use scd_notify::{NotifyConfig, NotifyDriver, PreparedAlert};
use scd_tray::TrayShellEvent;
use serde_json::{Value, json};
use tokio::sync::watch;

use common::{USER, next, subscribe};
use support::feed::{entry_of, post_from};
use support::{INC, Stack, TOKEN, conv, user};

const WAIT: Duration = Duration::from_secs(30);

#[derive(Clone)]
struct Shown(Arc<watch::Sender<Vec<PreparedAlert>>>);

impl NotifyDriver for Shown {
    fn show(&self, alert: &PreparedAlert) {
        self.0.send_modify(|shown| shown.push(alert.clone()));
    }
}

fn release_track(id: u64, artist: &str, created_at: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": format!("Track {id}"),
        "duration": 120_000,
        "sharing": "public",
        "created_at": created_at,
        "permalink_url": format!("https://soundcloud.com/a/track-{id}"),
        "user": {
            "id": id + 100,
            "urn": format!("soundcloud:users:{}", id + 100),
            "username": artist,
        },
    })
}

async fn api_server() -> Server {
    let now = Utc::now().to_rfc3339();
    let uploads = json!({
        "collection": [
            release_track(2, "Fresh Artist", &now),
            release_track(1, "Seen Artist", &now),
        ],
        "has_more": false,
    })
    .to_string();
    Server::start(move |hit: &Hit| match hit.path.split('?').next() {
        Some("/me") => Reply::json(200, USER),
        Some("/me/subscription") => Reply::json(200, r#"{"premium":true}"#),
        Some("/me/followings/tracks") => Reply::json(200, &uploads),
        _ => Reply::json(200, "{}"),
    })
    .await
}

async fn wait_slice(host: &scd_host::Host, key: &str, done: impl Fn(&Value) -> bool) -> Value {
    let read = || {
        host.app()
            .store()
            .get(key)
            .map(|found| (*found.value).clone())
    };
    let mut changes = host.app().store().bus().subscribe();
    let deadline = tokio::time::Instant::now() + WAIT;
    loop {
        let now = read();
        if let Some(value) = now.as_ref()
            && done(value)
        {
            return value.clone();
        }
        if tokio::time::timeout_at(deadline, changes.recv())
            .await
            .is_err()
        {
            panic!("{key} never reached expected state: {now:?}");
        }
    }
}

async fn wait_alert(shown: &Shown, prefix: &str) -> PreparedAlert {
    let mut seen = shown.0.subscribe();
    tokio::time::timeout(
        WAIT,
        seen.wait_for(|alerts| alerts.iter().any(|alert| alert.id.starts_with(prefix))),
    )
    .await
    .unwrap_or_else(|_| panic!("no {prefix} alert within {WAIT:?}"))
    .unwrap()
    .iter()
    .find(|alert| alert.id.starts_with(prefix))
    .unwrap()
    .clone()
}

async fn wait_raise_and_event(
    tray: &mut tokio::sync::broadcast::Receiver<TrayShellEvent>,
    socket: &mut common::Socket,
    event_name: &str,
) -> Value {
    let deadline = tokio::time::Instant::now() + WAIT;
    let mut raised = false;
    let mut payload = None;
    while !raised || payload.is_none() {
        tokio::select! {
            event = tokio::time::timeout_at(deadline, tray.recv()), if !raised => {
                if matches!(event.expect("window raise timed out").unwrap(), TrayShellEvent::ShowWindow) {
                    raised = true;
                }
            }
            message = next(socket), if payload.is_none() => {
                if message["type"] == "event" && message["name"] == event_name {
                    payload = Some(message["payload"].clone());
                }
            }
        }
    }
    payload.unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn release_alert_click_raises_and_opens_releases_while_chat_click_opens_chat() {
    let api = api_server().await;
    let stack = Stack::start().await;
    let shown = Shown(Arc::new(watch::Sender::new(Vec::new())));
    let api_base = api.base.clone();
    let origin = stack.origin.base.clone();
    let pin = stack.origin.pin();
    let driver = shown.clone();
    let fixture = common::start_custom(
        |dir| {
            let seen = json!({
                "state": {
                    "owner": "soundcloud:users:7",
                    "urns": ["soundcloud:tracks:1"],
                },
                "version": 0,
            });
            fs::write(dir.join("sc-releases-seen.json"), seen.to_string()).unwrap();
        },
        move |setup| {
            let status = setup.api.status.clone();
            setup.api = endpoints(&api_base, &api_base, &status);
            setup.chat.origin = Some(origin);
            setup.chat.pin = Some(pin);
            setup.notify = NotifyConfig::custom(Box::new(driver));
            setup.library_timing.release_first = Duration::from_millis(50);
            setup.library_timing.release_every = Duration::from_secs(3600);
        },
    )
    .await;

    let first = conv(1);
    let conv_id = first.id;
    let chat = fixture.host.app().state::<Chat>().clone();
    stack.script(&chat, vec![first], vec![user(PEER, "Peer")]);

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    subscribe(&mut socket, &[RELEASES_OPEN_EVENT, OPEN_EVENT]).await;
    let mut tray = fixture.host.tray_events();

    fixture
        .host
        .app()
        .state::<Auth>()
        .set_session(TOKEN)
        .await
        .unwrap();
    let status = wait_slice(&fixture.host, STATUS_KEY, |s| s["phase"] == "ready").await;
    assert_eq!(status["user"], ME);

    stack.origin.feed.offer(sc_chat::testkit::fixtures::answer(
        2,
        INC,
        vec![entry_of(
            conv_id,
            3,
            vec![post_from(conv_id, 3, PEER, "hello there")],
        )],
    ));
    chat.runtime().kick();
    stack.origin.feed.applied("chat message applied").await;

    let release_alert = wait_alert(&shown, "releases:").await;
    let chat_alert = wait_alert(&shown, "chat:").await;
    assert_eq!(chat_alert.id, format!("chat:{conv_id}"));

    while tray.try_recv().is_ok() {}
    fixture.host.notify().clicked(&release_alert.id);
    let release_payload = wait_raise_and_event(&mut tray, &mut socket, RELEASES_OPEN_EVENT).await;
    assert!(release_payload.is_null());

    while tray.try_recv().is_ok() {}
    fixture.host.notify().clicked(&chat_alert.id);
    let chat_payload = wait_raise_and_event(&mut tray, &mut socket, OPEN_EVENT).await;
    assert_eq!(chat_payload, json!({ "conv": conv_id }));
}
