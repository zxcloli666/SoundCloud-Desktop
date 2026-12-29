use super::activity_rank::{ActivityRankContext, collect_rank_context, sort_key};
use super::types::{HomeActivityItem, HomeActivityView, HomePlayActivityArgs};
use super::{HomeBlock, HomeController, HomeLayoutView, MountState};
use crate::ui_gate::main_visible;
use crate::ui_search::encode_uri;
use crate::ui_tags::{normalize_tag, normalize_user_id, sync_user_tags};
use crate::ui_together::valid_cover;
use sc_api::{Api, Call};
use sc_app::{App, Slice};
use sc_player::Player;
use sc_rooms::{OpenRoomItem, RoomOpenList, Rooms};
use sc_rpc::RpcError;
use serde::Deserialize;
use std::collections::HashMap;
use std::time::{Duration, Instant};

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

impl MountState {
    pub(super) fn sync_activity(&mut self, layout: &HomeLayoutView) -> bool {
        let visible = layout.blocks.contains(&HomeBlock::Activity);
        if self.activity_visible == visible {
            return false;
        }
        self.activity_visible = visible;
        self.revision = self.revision.wrapping_add(1);
        self.mounted && visible
    }

    pub(super) fn activity_enabled(&self, visible: bool) -> bool {
        self.mounted && self.activity_visible && visible
    }
}

pub(super) async fn run(app: &App, slice: &Slice<HomeActivityView>) {
    let updates = async {
        let home = app.state::<HomeController>();
        let mut tick = tokio::time::interval(Duration::from_secs(15));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = tick.tick() => {}
                _ = home.opened.notified() => {}
            }
            refresh_live_activity(app, slice).await;
        }
    };
    let presence = async {
        let mut tick = tokio::time::interval(Duration::from_secs(15));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tick.tick().await;
            super::presence::publish(app).await;
        }
    };
    tokio::select! { _ = updates => {}, _ = presence => {} }
}

fn non_empty(value: Option<String>) -> Option<String> {
    value.and_then(|raw| {
        let trimmed = raw.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    })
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
                if key == user_key {
                    item.has_star |= room.star_host;
                }
                has_style |= room_has_style(room);
                is_full = room_is_full(room);
                if key == user_key && non_empty(item.avatar_url.clone()).is_none() {
                    item.avatar_url = non_empty(room.host_avatar_url.clone());
                }
                if non_empty(item.artwork_url.clone()).is_none() {
                    item.artwork_url = room_artwork(room);
                }
            }
        }

        ranked.push((item, has_style, is_full));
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
    let home = app.state::<HomeController>();
    let mount = || {
        home.mount
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    };
    let revision = {
        let mut state = mount();
        if !state.activity_enabled(main_visible(app)) {
            return;
        }
        state.revision = state.revision.wrapping_add(1);
        state.revision
    };
    let started = Instant::now();
    let auth = store.get(sc_auth::SLICE_KEY);
    if !auth
        .as_ref()
        .is_some_and(|s| s.value.get("logged_in").and_then(|v| v.as_bool()) == Some(true))
    {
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
    let state = mount();
    if state.revision != revision
        || !state.activity_enabled(main_visible(app))
        || auth.map(|s| s.version) != store.get(sc_auth::SLICE_KEY).map(|s| s.version)
    {
        return;
    }
    let live_items: Vec<(HomeActivityItem, bool)> = match live_res {
        Ok(res) => {
            let items: Vec<(HomeActivityItem, bool)> = res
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
            sync_user_tags(app, tag_entries, Some(started));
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
    super::presence::publish(&app).await;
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
