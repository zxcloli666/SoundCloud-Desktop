use std::collections::{HashMap, HashSet};

use sc_rooms::{OpenRoomItem, RoomOpenList};

use super::activity_rank::{ActivityRankContext, sort_key};
use super::types::HomeActivityItem;
use crate::ui_tags::{normalize_tag, normalize_user_id};
use crate::ui_together::valid_cover;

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
