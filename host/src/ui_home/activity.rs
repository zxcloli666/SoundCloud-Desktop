use std::collections::{HashMap, HashSet};

use sc_api::{Api, Call};
use sc_app::{App, Slice, Store};
use sc_player::Player;
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::types::{HomeActivityItem, HomeActivityView, HomePlayActivityArgs};
use crate::ui_tags::{TagsSlices, UI_USER_TAGS_KEY, UserTagsView, normalize_user_id};

#[derive(Deserialize)]
struct LiveApiResponse {
    #[serde(default)]
    items: Vec<HomeActivityItem>,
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

#[derive(Default, PartialEq, Eq)]
pub struct PresenceSnap {
    logged_in: bool,
    username: String,
    avatar_url: Option<String>,
    track_urn: String,
    title: String,
    artist: String,
    artwork_url: Option<String>,
    room_host_id: Option<String>,
    playing: bool,
    visible: bool,
}

fn read_presence(store: &Store, player: &Player) -> PresenceSnap {
    let auth = store.get(sc_auth::SLICE_KEY);
    let logged_in = auth
        .as_ref()
        .and_then(|msg| msg.value.get("logged_in"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !logged_in {
        return PresenceSnap::default();
    }
    let username = auth
        .as_ref()
        .and_then(|msg| msg.value.get("username"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let avatar_url = auth
        .as_ref()
        .and_then(|msg| msg.value.get("avatar_url"))
        .and_then(Value::as_str)
        .map(str::to_string);

    let now = player.now();
    let playing = now.playing;
    let track_urn = now.track.clone().unwrap_or_default();
    let player_track = store.get(crate::ui_player::UI_PLAYER_TRACK_KEY);
    let title = player_track
        .as_ref()
        .and_then(|msg| msg.value.get("title"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let artist = player_track
        .as_ref()
        .and_then(|msg| msg.value.get("artist"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let artwork_url = player_track
        .as_ref()
        .and_then(|msg| msg.value.get("artwork_url"))
        .and_then(Value::as_str)
        .map(str::to_string);

    let room_state = store.get(sc_rooms::STATE_KEY);
    let room_host_id = room_state
        .as_ref()
        .filter(|msg| {
            msg.value
                .get("in_room")
                .and_then(Value::as_bool)
                .unwrap_or(false)
                && msg
                    .value
                    .get("is_public")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
        })
        .and_then(|msg| msg.value.get("host_id"))
        .and_then(Value::as_str)
        .map(str::to_string);

    let visible = store
        .get(scd_settings::SLICE_KEY)
        .and_then(|msg| {
            msg.value
                .get("share_listening_activity")
                .and_then(Value::as_bool)
        })
        .unwrap_or(true);

    PresenceSnap {
        logged_in,
        username,
        avatar_url,
        track_urn,
        title,
        artist,
        artwork_url,
        room_host_id,
        playing,
        visible,
    }
}

pub async fn push_presence_if_changed(
    api: &Api,
    store: &Store,
    player: &Player,
    last: &mut Option<PresenceSnap>,
) {
    let snap = read_presence(store, player);
    if !snap.logged_in || snap.username.is_empty() {
        *last = None;
        return;
    }
    if last.as_ref() == Some(&snap) {
        return;
    }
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
    if api
        .call::<Value>(Call::put("/me/activity").json(&body).quiet())
        .await
        .is_ok()
    {
        *last = Some(snap);
    }
}

pub async fn refresh_live_activity(app: &App, slice: &Slice<HomeActivityView>) {
    let store = app.store();
    let logged_in = store
        .get(sc_auth::SLICE_KEY)
        .and_then(|msg| msg.value.get("logged_in").and_then(Value::as_bool))
        .unwrap_or(false);
    if !logged_in {
        slice.set(HomeActivityView::default());
        return;
    }

    let api = app.state::<Api>();
    let mut items = match api
        .call::<LiveApiResponse>(Call::get("/activity/live").quiet())
        .await
    {
        Ok(res) => res.items,
        Err(_) => Vec::new(),
    };

    let open_rooms = read_open_rooms(store);
    let mut seen_hosts: HashSet<String> = HashSet::new();
    for item in &mut items {
        if let Some(host_id) = item.room_host_id.as_deref() {
            let key = normalize_user_id(host_id);
            if let Some(room) = open_rooms.get(&key) {
                item.room_listeners = Some(room.listeners);
                item.room_max_listeners = Some(room.max_listeners);
                seen_hosts.insert(key);
            }
        }
    }

    for (host_id, room) in open_rooms {
        if seen_hosts.contains(&host_id) {
            continue;
        }
        items.push(HomeActivityItem {
            user_urn: host_id.clone(),
            username: room.host_name,
            avatar_url: room.host_avatar,
            track_urn: room.track_urn,
            title: room.track_title,
            artist: room.track_artist,
            artwork_url: room.track_artwork,
            room_host_id: Some(host_id),
            room_listeners: Some(room.listeners),
            room_max_listeners: Some(room.max_listeners),
            has_star: false,
            tag: None,
            updated_secs_ago: 0,
        });
    }

    let tags_slices = app.state::<TagsSlices>();
    let mut tags_view = store
        .get(UI_USER_TAGS_KEY)
        .and_then(|msg| serde_json::from_value::<UserTagsView>((*msg.value).clone()).ok())
        .unwrap_or_default();
    let mut changed = false;
    for item in &items {
        if let Some(tag) = &item.tag {
            let id = normalize_user_id(&item.user_urn);
            if tags_view.tags.get(&id) != Some(tag) {
                tags_view.tags.insert(id, tag.clone());
                changed = true;
            }
        }
    }
    if changed {
        tags_slices.tags.set(tags_view);
    }

    slice.set(HomeActivityView {
        items,
        loading: false,
    });
}

struct OpenRoomMeta {
    host_name: String,
    host_avatar: Option<String>,
    track_urn: String,
    track_title: String,
    track_artist: String,
    track_artwork: Option<String>,
    listeners: u32,
    max_listeners: u32,
}

fn read_open_rooms(store: &Store) -> HashMap<String, OpenRoomMeta> {
    let mut out = HashMap::new();
    let Some(open) = store.get(sc_rooms::OPEN_KEY) else {
        return out;
    };
    let Some(rooms) = open.value.get("rooms").and_then(Value::as_array) else {
        return out;
    };
    for room in rooms {
        let Some(host_id) = room.get("host_id").and_then(Value::as_str) else {
            continue;
        };
        let host_name = room
            .get("host_name")
            .and_then(Value::as_str)
            .unwrap_or("Room")
            .to_string();
        let host_avatar = room
            .get("host_avatar")
            .and_then(Value::as_str)
            .map(str::to_string);
        let track = room.get("track");
        let track_urn = track
            .and_then(|t| t.get("urn"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let track_title = track
            .and_then(|t| t.get("title"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let track_artist = track
            .and_then(|t| t.get("artist"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let track_artwork = track
            .and_then(|t| t.get("artwork"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let listeners = room.get("listeners").and_then(Value::as_u64).unwrap_or(1) as u32;
        let max_listeners = room
            .get("max_listeners")
            .and_then(Value::as_u64)
            .unwrap_or(10) as u32;
        if track_title.is_empty() {
            continue;
        }
        out.insert(
            normalize_user_id(host_id),
            OpenRoomMeta {
                host_name,
                host_avatar,
                track_urn,
                track_title,
                track_artist,
                track_artwork,
                listeners,
                max_listeners,
            },
        );
    }
    out
}

pub async fn refresh_activity(app: App, _: ()) -> Result<bool, RpcError> {
    let mut last = None;
    push_presence_if_changed(
        app.state::<Api>(),
        app.store(),
        app.state::<Player>(),
        &mut last,
    )
    .await;
    let slice = app.state::<Slice<HomeActivityView>>();
    refresh_live_activity(&app, slice).await;
    Ok(true)
}

pub async fn play_activity(app: App, args: HomePlayActivityArgs) -> Result<bool, RpcError> {
    let urn = args.track_urn.trim().to_string();
    if urn.is_empty() {
        return Ok(false);
    }
    let api = app.state::<Api>();
    let player = app.state::<Player>();
    if let Ok(track) = api
        .call::<sc_model::Track>(Call::get(format!("/tracks/{urn}")).quiet())
        .await
    {
        player.play(track.clone(), Some(vec![track]), None);
        return Ok(true);
    }
    Ok(false)
}
