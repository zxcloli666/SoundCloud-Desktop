#![allow(dead_code)]

mod overlay;
pub mod server;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use sc_api::testing::endpoints;
use sc_app::{App, Change};
use sc_lyrics::{ACTIVE_KEY, FAMILY};
use sc_palette::CURRENT_KEY as PALETTE_KEY;
use sc_player::{CLOCK_KEY, NOW_KEY, SPECTRUM_STREAM};
use sc_scrobble::LIVE_KEY as SCROBBLE_LIVE_KEY;
use sc_video::{NOW_KEY as VIDEO_NOW_KEY, SYNC_KEY as VIDEO_SYNC_KEY};
use scd_discord::{Activity, DriverError, PresenceDriver};
use scd_host::{Host, UI_HOME_UP_NEXT_KEY, UI_PLAYER_TRACK_KEY};
use scd_media_keys::{MediaKeysDriver, PlaybackState, TrackMetadata};
use serde_json::{Value, json};
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;

use crate::common::{self, Fixture, Socket, bases, eventually};
use server::MediaServer;

const VISUAL_SLICES: &[&str] = &[
    CLOCK_KEY,
    PALETTE_KEY,
    ACTIVE_KEY,
    VIDEO_NOW_KEY,
    VIDEO_SYNC_KEY,
    SCROBBLE_LIVE_KEY,
    UI_PLAYER_TRACK_KEY,
    UI_HOME_UP_NEXT_KEY,
];

#[derive(Clone, Default)]
pub struct MediaLog(Arc<Mutex<Vec<String>>>);

impl MediaLog {
    pub fn has(&self, title: &str) -> bool {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .any(|t| t == title)
    }
}

impl MediaKeysDriver for MediaLog {
    fn set_metadata(&self, metadata: &TrackMetadata) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(metadata.title.clone());
    }
    fn set_playback(&self, _: PlaybackState) {}
    fn clear(&self) {}
    fn attach_window(&self, _: isize) {}
    fn shutdown(&self) {}
}

#[derive(Clone, Default)]
pub struct DiscordLog(Arc<Mutex<Vec<String>>>);

impl DiscordLog {
    pub fn has(&self, line: &str) -> bool {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .any(|l| l == line)
    }
}

impl PresenceDriver for DiscordLog {
    fn connect(&mut self) -> Result<(), DriverError> {
        Ok(())
    }
    fn set(&mut self, activity: &Activity) -> Result<(), DriverError> {
        let d = activity.details.as_deref().unwrap_or("-");
        let s = activity.state.as_deref().unwrap_or("-");
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(format!("{d} | {s}"));
        Ok(())
    }
    fn clear(&mut self) -> Result<(), DriverError> {
        Ok(())
    }
    fn close(&mut self) {}
}

pub fn plain_track(id: i64, urn: &str) -> Value {
    json!({
        "id": id,
        "urn": urn,
        "title": format!("Song {id}"),
        "duration": 60_000,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" },
    })
}

pub async fn send(socket: &mut Socket, msg: Value) {
    socket.send(Message::text(msg.to_string())).await.unwrap();
}

pub async fn wait_binary(socket: &mut Socket) -> Vec<u8> {
    timeout(Duration::from_secs(10), async {
        loop {
            match socket.next().await.unwrap().unwrap() {
                Message::Binary(bytes) => return bytes.to_vec(),
                Message::Text(_) | Message::Ping(_) | Message::Pong(_) => {}
                other => panic!("unexpected frame waiting for binary: {other:?}"),
            }
        }
    })
    .await
    .expect("no binary spectrum frame arrived")
}

pub async fn assert_silent(socket: &mut Socket, duration: Duration) {
    let res = timeout(duration, socket.next()).await;
    assert!(
        res.is_err(),
        "hidden client received unexpected frame: {res:?}"
    );
}

pub fn ui_track_urn(host: &Host) -> Value {
    host.app()
        .snapshot(&[UI_PLAYER_TRACK_KEY.to_owned()])
        .slices
        .first()
        .map(|s| s.value["urn"].clone())
        .unwrap_or(Value::Null)
}

pub fn slice_val(app: &App, key: &str) -> Value {
    app.store()
        .get(key)
        .map(|s| Value::clone(&s.value))
        .unwrap_or(Value::Null)
}

pub fn spawn_visual_counter(app: &App) -> (Arc<AtomicUsize>, tokio::task::JoinHandle<()>) {
    let mut rx = app.store().bus().subscribe();
    let count = Arc::new(AtomicUsize::new(0));
    let out = count.clone();
    let task = tokio::spawn(async move {
        while let Ok(change) = rx.recv().await {
            if let Change::Slice(slice) = change
                && (VISUAL_SLICES.contains(&slice.key.as_ref()) || slice.key.starts_with(FAMILY))
            {
                count.fetch_add(1, Ordering::SeqCst);
            }
        }
    });
    (out, task)
}

pub async fn start_media_host(durations: &[(i64, f32)], related: &[i64]) -> (Fixture, MediaServer) {
    let server = MediaServer::start(durations, related).await;
    let base = server.base.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.api = endpoints(&base, &base, &base);
            setup.bases = bases(&base);
            setup.images_upstream = format!("{base}/covers");
            setup.video_source = sc_video::SourceRule::Origin(base.clone());
            setup.scrobble = sc_scrobble::Endpoints {
                lastfm_api: format!("{base}/2.0/"),
                lastfm_auth_page: format!("{base}/auth/"),
                listenbrainz_api: format!("{base}/1"),
                listenbrainz_site: format!("{base}/user"),
            };
        },
    )
    .await;
    (fixture, server)
}

pub async fn sign_in_and_open_hidden_main(fixture: &Fixture, cookie: &str) -> Socket {
    let app = fixture.host.app().clone();
    fixture
        .rpc(cookie, "auth.set_session", json!({ "token": "tkn" }))
        .await;
    eventually("user signed in", || {
        let app = app.clone();
        async move { slice_val(&app, "auth.session")["logged_in"] == true }
    })
    .await;
    fixture
        .rpc(cookie, "ui.home_mount", json!({ "mounted": true }))
        .await;
    let mut main = fixture.socket(cookie).await;
    fixture.host.set_surface("main", false);
    send(
        &mut main,
        json!({ "type": "visibility", "surface": "main", "visible": false }),
    )
    .await;
    send(
        &mut main,
        json!({ "type": "subscribe", "keys": [NOW_KEY, CLOCK_KEY, UI_PLAYER_TRACK_KEY] }),
    )
    .await;
    send(
        &mut main,
        json!({ "type": "listen", "streams": [SPECTRUM_STREAM] }),
    )
    .await;
    eventually("drawing off", || {
        let app = app.clone();
        async move { !app.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(120)).await;
    main
}

pub async fn show_main(fixture: &Fixture, main: &mut Socket) {
    fixture.host.set_surface("main", true);
    send(
        main,
        json!({ "type": "visibility", "surface": "main", "visible": true }),
    )
    .await;
}
