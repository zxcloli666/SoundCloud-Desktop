use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use sc_api::{Api, Call};
use sc_app::{App, Slice, Store};
use sc_player::Player;
use sc_rooms::{OpenRoomItem, RoomOpenList, RoomPhase, RoomState, Rooms};
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::activity_rank::{ActivityRankContext, collect_rank_context, sort_key};
use super::types::{HomeActivityItem, HomeActivityView, HomePlayActivityArgs};
use crate::ui_search::encode_uri;
use crate::ui_tags::{normalize_tag, normalize_user_id, sync_user_tags};
use crate::ui_together::valid_cover;

const PRESENCE_HEARTBEAT: Duration = Duration::from_secs(45);

#[derive(Deserialize)]
struct LiveApiItem {
    #[serde(flatten)]
    item: HomeActivityItem,
    #[serde(default)]
    has_nick_style: bool,
}

#[derive(Deserialize)]
struct LiveApiResponse {
    #[serde(default)]
    items: Vec<LiveApiItem>,
}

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

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
struct ActivitySettingsSnap {
    #[serde(default = "default_true")]
    share_listening_activity: bool,
}

impl Default for ActivitySettingsSnap {
    fn default() -> Self {
        Self {
            share_listening_activity: true,
        }
    }
}

fn default_true() -> bool {
    true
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

fn read_json<T: serde::de::DeserializeOwned + Default>(store: &Store, key: &str) -> T {
    let slice = store.get(key);
    parse_json(slice.as_ref().map(|msg| msg.value.as_ref()))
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
    let avatar_url = non_empty(user.avatar_url);

    let track: PlayerTrackSnap = parse_json(track_val);
    let track_urn = now_track.unwrap_or_default().trim().to_owned();
    if now_playing && !track_urn.is_empty() {
        let track_matches = track
            .urn
            .as_deref()
            .map(str::trim)
            .is_some_and(|u| u == track_urn);
        if !track_matches || (!track.is_local && track.title.trim().is_empty()) {
            return None;
        }
    }
    let playable = !track.is_local && !track_urn.is_empty() && !track.title.trim().is_empty();
    let playing = now_playing && playable;

    let room: RoomState = parse_json(room_val);
    let room_host_id =
        if matches!(room.phase, RoomPhase::Live | RoomPhase::Reconnecting) && room.public {
            non_empty(room.host_id)
        } else {
            None
        };

    let settings: ActivitySettingsSnap = parse_json(settings_val);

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
        visible: settings.share_listening_activity,
    })
}

fn non_empty_str(value: Option<&str>) -> Option<String> {
    value.and_then(|raw| {
        let trimmed = raw.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    })
}

fn track_value_for_presence(
    store: &Store,
    now_track: Option<&str>,
    current: Option<&sc_model::Track>,
) -> Option<Value> {
    let urn = now_track.map(str::trim).filter(|s| !s.is_empty())?;
    if urn.starts_with("local:") {
        return Some(serde_json::json!({
            "urn": urn,
            "is_local": true,
            "title": "",
            "artist": "",
            "cover_raw": null,
        }));
    }
    if let Some(slice) = store.get(&format!("track:{urn}")) {
        let v = &slice.value;
        let title = non_empty_str(v.pointer("/display/title").and_then(Value::as_str))
            .or_else(|| non_empty_str(v.get("title").and_then(Value::as_str)))
            .unwrap_or_default();
        let artist = non_empty_str(v.pointer("/display/artist_line").and_then(Value::as_str))
            .or_else(|| non_empty_str(v.pointer("/user/username").and_then(Value::as_str)))
            .unwrap_or_default();
        let cover_raw = non_empty_str(v.get("artwork_url").and_then(Value::as_str))
            .or_else(|| non_empty_str(v.pointer("/user/avatar_url").and_then(Value::as_str)));
        if !title.is_empty() {
            return Some(serde_json::json!({
                "urn": urn,
                "is_local": false,
                "title": title,
                "artist": artist,
                "cover_raw": cover_raw,
            }));
        }
    }
    if let Some(track) = current
        && track.urn.trim() == urn
    {
        let title = track.title.trim().to_owned();
        let artist = track.user.username.trim().to_owned();
        let cover_raw = non_empty(track.artwork_url.clone())
            .or_else(|| non_empty(track.user.avatar_url.clone()));
        return Some(serde_json::json!({
            "urn": urn,
            "is_local": false,
            "title": title,
            "artist": artist,
            "cover_raw": cover_raw,
        }));
    }
    store
        .get(crate::ui_player::UI_PLAYER_TRACK_KEY)
        .map(|m| (*m.value).clone())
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

pub async fn push_presence_if_changed(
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

fn room_artwork(room: &OpenRoomItem) -> Option<String> {
    valid_cover(room.cover.as_ref(), room.star_host)
        .map(|cover| cover.url.clone())
        .or_else(|| {
            room.track
                .as_ref()
                .and_then(|track| non_empty(track.artwork_url.clone()))
        })
}

fn room_has_style(room: &OpenRoomItem) -> bool {
    valid_cover(room.cover.as_ref(), room.star_host).is_some()
        || (room.star_host && room.backdrop.is_some())
}

fn to_user_urn(raw: &str) -> String {
    let clean = raw.trim();
    if clean.is_empty() || clean.starts_with("soundcloud:users:") || clean.starts_with("scd:users:")
    {
        return clean.to_owned();
    }
    if clean.starts_with("scd_") {
        format!("scd:users:{clean}")
    } else {
        format!("soundcloud:users:{clean}")
    }
}

fn room_is_full(room: &OpenRoomItem) -> bool {
    room.full || (room.capacity > 0 && room.listeners >= room.capacity)
}

pub(crate) fn merge_live_items(
    live: Vec<(HomeActivityItem, bool)>,
    open_list: &RoomOpenList,
    ctx: &ActivityRankContext,
) -> Vec<HomeActivityItem> {
    let mut rooms_by_key: HashMap<String, &OpenRoomItem> = HashMap::new();
    for room in &open_list.rooms {
        if room
            .track
            .as_ref()
            .is_none_or(|t| t.title.trim().is_empty())
        {
            continue;
        }
        rooms_by_key.insert(normalize_user_id(&room.host_id), room);
    }

    let mut seen_hosts: HashSet<String> = HashSet::new();
    let mut ranked: Vec<(HomeActivityItem, bool, bool)> = Vec::with_capacity(live.len());

    for (mut item, api_has_style) in live {
        item.user_urn = to_user_urn(&item.user_urn);
        let user_key = normalize_user_id(&item.user_urn);
        let mut has_style = api_has_style || ctx.nick_styles.contains(&user_key);
        let mut is_full = false;

        if let Some(host_id) = item.room_host_id.as_deref() {
            let key = normalize_user_id(host_id);
            if let Some(room) = rooms_by_key.get(&key).copied() {
                item.room_host_id = Some(room.host_id.clone());
                item.room_listeners = Some(room.listeners.min(u32::MAX as usize) as u32);
                item.room_max_listeners = Some(room.capacity.min(u32::MAX as usize) as u32);
                item.has_star |= room.star_host;
                has_style |= room_has_style(room);
                is_full = room_is_full(room);
                if non_empty(item.avatar_url.clone()).is_none() {
                    item.avatar_url = non_empty(room.host_avatar_url.clone());
                }
                if non_empty(item.artwork_url.clone()).is_none() {
                    item.artwork_url = room_artwork(room);
                }
                seen_hosts.insert(key);
            }
        }

        ranked.push((item, has_style, is_full));
    }

    for room in &open_list.rooms {
        let Some(track) = room.track.as_ref() else {
            continue;
        };
        if track.title.trim().is_empty() {
            continue;
        }
        let key = normalize_user_id(&room.host_id);
        if !seen_hosts.insert(key.clone()) {
            continue;
        }
        let username = if room.host_name.trim().is_empty() {
            "Room".to_owned()
        } else {
            room.host_name.clone()
        };
        let has_style = room_has_style(room) || ctx.nick_styles.contains(&key);
        let is_full = room_is_full(room);
        let tag = ctx.user_tags.get(&key).cloned().and_then(normalize_tag);
        ranked.push((
            HomeActivityItem {
                user_urn: to_user_urn(&room.host_id),
                username,
                avatar_url: non_empty(room.host_avatar_url.clone()),
                track_urn: String::new(),
                title: track.title.clone(),
                artist: track.artist.clone().unwrap_or_default(),
                artwork_url: room_artwork(room),
                room_host_id: Some(room.host_id.clone()),
                room_listeners: Some(room.listeners.min(u32::MAX as usize) as u32),
                room_max_listeners: Some(room.capacity.min(u32::MAX as usize) as u32),
                has_star: room.star_host,
                tag,
                updated_secs_ago: 0,
            },
            has_style,
            is_full,
        ));
    }

    ranked.sort_by_key(|(item, has_style, is_full)| {
        let user_key = normalize_user_id(&item.user_urn);
        let is_friend = ctx.friends.contains(&user_key);
        sort_key(item, *has_style, is_friend, *is_full)
    });

    ranked.into_iter().map(|(item, _, _)| item).collect()
}

pub async fn refresh_live_activity(app: &App, slice: &Slice<HomeActivityView>) {
    let store = app.store();
    let auth: AuthSnap = read_json(store, sc_auth::SLICE_KEY);
    if !auth.logged_in {
        slice.set_if_changed(HomeActivityView::default());
        return;
    }

    let api = app.state::<Api>();
    let rooms = app.state::<Rooms>();
    let (live_res, open_list) = tokio::join!(
        api.call::<LiveApiResponse>(Call::get("/activity/live").quiet()),
        async {
            let current = rooms.open_rooms_state();
            if current.watching {
                current
            } else {
                rooms.refresh_open().await
            }
        }
    );
    let live_items: Vec<(HomeActivityItem, bool)> = match live_res {
        Ok(res) => {
            let mut items: Vec<(HomeActivityItem, bool)> = res
                .items
                .into_iter()
                .map(|mut entry| {
                    entry.item.tag = entry.item.tag.take().and_then(normalize_tag);
                    (entry.item, entry.has_nick_style)
                })
                .collect();
            let tag_entries = items
                .iter()
                .map(|(item, _)| (item.user_urn.clone(), item.tag.clone()))
                .collect();
            sync_user_tags(app, tag_entries);
            items.shrink_to_fit();
            items
        }
        Err(err) => {
            tracing::debug!(error = %err, "activity live fetch failed");
            Vec::new()
        }
    };
    let rank_ctx = collect_rank_context(store);
    let items = merge_live_items(live_items, &open_list, &rank_ctx);

    slice.set_if_changed(HomeActivityView {
        items,
        loading: false,
    });
}

pub async fn refresh_activity(app: App, _: ()) -> Result<bool, RpcError> {
    let mut tracker = PresenceTracker::default();
    push_presence_if_changed(
        app.state::<Api>(),
        app.store(),
        app.state::<Player>(),
        &mut tracker,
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
    let encoded = encode_uri(&urn);
    if let Ok(track) = api
        .call::<sc_model::Track>(Call::get(format!("/tracks/{encoded}")).quiet())
        .await
    {
        player.play(track.clone(), Some(vec![track]), None);
        return Ok(true);
    }
    Ok(false)
}
