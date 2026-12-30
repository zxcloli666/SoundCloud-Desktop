mod metadata;

use std::time::{Duration, Instant};

use sc_api::{Api, Call};
use sc_app::{App, Store};
use sc_player::Player;
use sc_rooms::{RoomPhase, RoomState};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use self::metadata::track_value_for_presence;

const PRESENCE_HEARTBEAT: Duration = Duration::from_secs(45);

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
struct AuthUserSnap {
    username: String,
    avatar_url: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
struct AuthSnap {
    logged_in: bool,
    user: Option<AuthUserSnap>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
struct PlayerTrackSnap {
    urn: Option<String>,
    is_local: bool,
    title: String,
    artist: String,
    cover_raw: Option<String>,
}

#[derive(Serialize)]
struct PutActivityBody<'a> {
    username: &'a str,
    avatar_url: Option<&'a str>,
    track_urn: &'a str,
    title: &'a str,
    artist: &'a str,
    artwork_url: Option<&'a str>,
    room_host_id: Option<&'a str>,
    playing: bool,
    visible: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct PresenceSnap {
    pub(crate) logged_in: bool,
    pub(crate) username: String,
    pub(crate) avatar_url: Option<String>,
    pub(crate) track_urn: String,
    pub(crate) title: String,
    pub(crate) artist: String,
    pub(crate) artwork_url: Option<String>,
    pub(crate) room_host_id: Option<String>,
    pub(crate) playing: bool,
    pub(crate) visible: bool,
}

#[derive(Default)]
pub struct PresenceTracker {
    last: Option<PresenceSnap>,
    auth_version: Option<u64>,
    sent_at: Option<Instant>,
}

fn non_empty(value: Option<String>) -> Option<String> {
    value.and_then(|raw| {
        let trimmed = raw.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    })
}

fn parse_json<T: serde::de::DeserializeOwned + Default>(value: Option<&Value>) -> T {
    value
        .and_then(|v| serde_json::from_value::<T>(v.clone()).ok())
        .unwrap_or_default()
}

pub(crate) fn build_presence_from_values(
    auth_val: Option<&Value>,
    track_val: Option<&Value>,
    room_val: Option<&Value>,
    settings_val: Option<&Value>,
    now_playing: bool,
    now_track: Option<&str>,
) -> Option<PresenceSnap> {
    let auth: AuthSnap = parse_json(auth_val);
    if !auth.logged_in {
        return Some(PresenceSnap::default());
    }
    let Some(user) = auth.user else {
        return Some(PresenceSnap::default());
    };
    let username = user.username.trim().to_owned();
    if username.is_empty() {
        return Some(PresenceSnap::default());
    }
    let share = settings_val
        .and_then(|s| s.get("share_listening_activity"))
        .and_then(Value::as_bool)
        .unwrap_or(true);
    if !share {
        return Some(PresenceSnap {
            logged_in: true,
            username,
            ..Default::default()
        });
    }
    let avatar_url = non_empty(user.avatar_url);

    let track: PlayerTrackSnap = parse_json(track_val);
    let track_urn = now_track.unwrap_or_default().trim().to_owned();
    let local = sc_local::is_local_urn(&track_urn) || track.is_local;
    let current = track.urn.as_deref() == Some(track_urn.as_str());
    if now_playing && !track_urn.is_empty() && !local && (!current || track.title.trim().is_empty())
    {
        return None;
    }
    let playable = current && !local && !track_urn.is_empty() && !track.title.trim().is_empty();
    let playing = now_playing && playable;

    let room: RoomState = parse_json(room_val);
    let room_host_id =
        if matches!(room.phase, RoomPhase::Live | RoomPhase::Reconnecting) && room.public {
            non_empty(room.host_id)
        } else {
            None
        };

    Some(PresenceSnap {
        logged_in: true,
        username,
        avatar_url,
        track_urn: if playable { track_urn } else { String::new() },
        title: if playable { track.title } else { String::new() },
        artist: if playable {
            track.artist
        } else {
            String::new()
        },
        artwork_url: if playable {
            non_empty(track.cover_raw)
        } else {
            None
        },
        room_host_id,
        playing,
        visible: true,
    })
}

pub(crate) fn build_presence(
    store: &Store,
    now_playing: bool,
    now_track: Option<&str>,
    current: Option<&sc_model::Track>,
) -> Option<PresenceSnap> {
    let auth = store.get(sc_auth::SLICE_KEY);
    let track = track_value_for_presence(store, now_track, current);
    let room = store.get(sc_rooms::STATE_KEY);
    let settings = store.get(scd_settings::SLICE_KEY);
    build_presence_from_values(
        auth.as_ref().map(|m| m.value.as_ref()),
        track.as_ref(),
        room.as_ref().map(|m| m.value.as_ref()),
        settings.as_ref().map(|m| m.value.as_ref()),
        now_playing,
        now_track,
    )
}

pub(super) async fn publish(app: &App) {
    let mut tracker = app.state::<super::SharedPresence>().lock().await;
    let api = app.state::<Api>();
    let store = app.store();
    let version = store.get(sc_auth::SLICE_KEY).map(|s| s.version);
    if tracker.auth_version != version {
        *tracker = PresenceTracker {
            auth_version: version,
            ..Default::default()
        };
    }
    let task = push_presence_if_changed(api, store, app.state::<Player>(), &mut tracker);
    let _ = tokio::time::timeout(Duration::from_secs(8), task).await;
}

async fn push_presence_if_changed(
    api: &Api,
    store: &Store,
    player: &Player,
    tracker: &mut PresenceTracker,
) {
    let now = player.now();
    let current = player.current();
    let Some(snap) = build_presence(store, now.playing, now.track.as_deref(), current.as_deref())
    else {
        return;
    };
    if !snap.logged_in || snap.username.is_empty() {
        tracker.last = None;
        tracker.sent_at = None;
        return;
    }
    let unchanged = tracker.last.as_ref() == Some(&snap);
    let needs_heartbeat = snap.playing
        && snap.visible
        && tracker
            .sent_at
            .is_none_or(|sent| sent.elapsed() >= PRESENCE_HEARTBEAT);
    if unchanged && !needs_heartbeat {
        return;
    }
    tracker.last = None;
    tracker.sent_at = None;
    let body = PutActivityBody {
        username: &snap.username,
        avatar_url: snap.avatar_url.as_deref(),
        track_urn: &snap.track_urn,
        title: &snap.title,
        artist: &snap.artist,
        artwork_url: snap.artwork_url.as_deref(),
        room_host_id: snap.room_host_id.as_deref(),
        playing: snap.playing,
        visible: snap.visible,
    };
    match api
        .call::<Value>(Call::put("/me/activity").json(&body).quiet())
        .await
    {
        Ok(_) => {
            tracker.last = Some(snap);
            tracker.sent_at = Some(Instant::now());
        }
        Err(err) => {
            tracing::debug!(error = %err, "activity push failed");
        }
    }
}
