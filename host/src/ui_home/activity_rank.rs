use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use sc_app::Store;
use sc_library::ListKey;
use serde::Deserialize;

use super::layout::{read_list, read_slice};
use super::types::HomeActivityItem;
use crate::ui_nick_styles::{NickStylesView, UI_NICK_STYLES_KEY};
use crate::ui_tags::{UI_USER_TAGS_KEY, UserTagView, UserTagsView, normalize_user_id};

#[derive(Default)]
pub(crate) struct ActivityRankContext {
    pub(crate) friends: HashSet<String>,
    pub(crate) nick_styles: HashSet<String>,
    pub(crate) user_tags: HashMap<String, UserTagView>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
struct ChatListSnap {
    ids: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
struct ChatConvSnap {
    peer: Option<String>,
    request: bool,
}

pub(crate) fn collect_rank_context(store: &Store) -> ActivityRankContext {
    let mut friends = HashSet::new();

    let followings = read_list(store, &ListKey::Followings);
    for urn in followings.items {
        let id = normalize_user_id(&urn);
        if !id.is_empty() {
            friends.insert(id);
        }
    }

    let chat_list: ChatListSnap = read_slice(store, sc_chat_app::LIST_KEY);
    for conv_id in chat_list.ids {
        let key = format!("{}{conv_id}", sc_chat_app::CONV_FAMILY);
        let conv: ChatConvSnap = read_slice(store, &key);
        if conv.request {
            continue;
        }
        if let Some(peer) = conv.peer {
            let id = normalize_user_id(&peer);
            if !id.is_empty() {
                friends.insert(id);
            }
        }
    }

    let styles_view: NickStylesView = read_slice(store, UI_NICK_STYLES_KEY);
    let nick_styles = styles_view
        .styles
        .into_keys()
        .map(|k| normalize_user_id(&k))
        .filter(|id| !id.is_empty())
        .collect();

    let tags_view: UserTagsView = read_slice(store, UI_USER_TAGS_KEY);
    let user_tags = tags_view
        .tags
        .into_iter()
        .map(|(k, v)| (normalize_user_id(&k), v))
        .filter(|(id, _)| !id.is_empty())
        .collect();

    ActivityRankContext {
        friends,
        nick_styles,
        user_tags,
    }
}

pub(crate) fn activity_group(has_star: bool, is_room: bool) -> u8 {
    match (has_star, is_room) {
        (true, true) => 0,
        (true, false) => 1,
        (false, true) => 2,
        (false, false) => 3,
    }
}

pub(crate) fn tag_rarity(tag: Option<&UserTagView>) -> u8 {
    let Some(tag) = tag else {
        return 5;
    };
    if tag.role.is_some() {
        return 0;
    }
    match tag.style.as_deref() {
        Some("mythic_void") => 1,
        Some("legendary_gold") => 2,
        Some("cyber_glitch" | "ember" | "prism" | "holo" | "xmas26") => 3,
        _ => {
            if tag
                .custom_label
                .as_deref()
                .is_some_and(|label| !label.trim().is_empty())
            {
                4
            } else {
                5
            }
        }
    }
}

pub(crate) fn sort_key(
    item: &HomeActivityItem,
    has_style: bool,
    is_friend: bool,
    is_full: bool,
) -> (u8, bool, bool, u8, bool, Reverse<u32>, u64) {
    let is_room = item.room_host_id.is_some();
    let listeners = if is_room {
        item.room_listeners.unwrap_or(0)
    } else {
        0
    };
    (
        activity_group(item.has_star, is_room),
        is_room && is_full,
        !is_friend,
        tag_rarity(item.tag.as_ref()),
        !has_style,
        Reverse(listeners),
        item.updated_secs_ago,
    )
}
