use crate::common;

use std::sync::{Arc, Mutex, PoisonError};

use common::{eventually, next_slice, slice, subscribe};
use scd_discord::{Activity, DiscordConfig, DiscordStatus, DriverError, PresenceDriver, SLICE_KEY};
use serde_json::{Value, json};

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<String>>>);

impl Log {
    fn push(&self, line: String) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(line);
    }

    fn lines(&self) -> Vec<String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn last(&self) -> Option<String> {
        self.lines().last().cloned()
    }
}

struct Recording(Log);

impl PresenceDriver for Recording {
    fn connect(&mut self) -> Result<(), DriverError> {
        self.0.push("connect".to_owned());
        Ok(())
    }

    fn set(&mut self, activity: &Activity) -> Result<(), DriverError> {
        let details = activity.details.as_deref().unwrap_or("-");
        let state = activity.state.as_deref().unwrap_or("-");
        let button = activity.button.is_some();
        self.0.push(format!("set {details} | {state} | {button}"));
        Ok(())
    }

    fn clear(&mut self) -> Result<(), DriverError> {
        self.0.push("clear".to_owned());
        Ok(())
    }

    fn close(&mut self) {
        self.0.push("close".to_owned());
    }
}

fn track() -> Value {
    json!({
        "id": 1,
        "urn": "soundcloud:tracks:1",
        "title": "Host Song",
        "duration": 60_000,
        "permalink_url": "https://soundcloud.com/fixture/host-song?utm=1",
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" },
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn presence_follows_player_and_settings_through_the_host() {
    let log = Log::default();
    let driver = Recording(log.clone());
    let fixture = common::start_custom(
        |_| {},
        move |setup| setup.discord = DiscordConfig::custom(Box::new(driver)),
    )
    .await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[SLICE_KEY]).await;
    assert_eq!(slice(&snapshot, SLICE_KEY), "idle");
    assert!(log.lines().is_empty());

    fixture
        .rpc(&cookie, "player.play", json!({ "track": track() }))
        .await;
    eventually("presence shown", || async {
        log.last().as_deref() == Some("set Host Song | fixture | true")
    })
    .await;
    assert_eq!(log.lines()[0], "connect");
    assert_eq!(next_slice(&mut socket, SLICE_KEY).await, "connected");
    assert_eq!(fixture.host.discord().status(), DiscordStatus::Connected);

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "discord_rpc_hide_paused": true }),
        )
        .await;
    fixture.rpc(&cookie, "player.pause", json!(null)).await;
    eventually("presence cleared on pause", || async {
        log.last().as_deref() == Some("clear")
    })
    .await;

    fixture.rpc(&cookie, "player.resume", json!(null)).await;
    eventually("presence back on resume", || async {
        log.last().as_deref() == Some("set Host Song | fixture | true")
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "discord_rpc_lyrics": true }),
        )
        .await;
    eventually("the lyric line from the lyrics module shown", || async {
        log.last().as_deref() == Some("set Host Song | la la la | true")
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "discord_rpc_lyrics": false }),
        )
        .await;
    eventually("the artist back without lyrics", || async {
        log.last().as_deref() == Some("set Host Song | fixture | true")
    })
    .await;

    drop(socket);
    drop(fixture);
    let lines = log.lines();
    assert_eq!(lines[lines.len() - 2..], ["clear", "close"]);
}
