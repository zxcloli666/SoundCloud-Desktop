use sc_app::Store;
use sc_chat::{Millis, RoomBackdrop, RoomImages};
use sc_chat_app::{BACKDROP_FAMILY, ChatBackdrop};
use sc_rooms::{CHAT_KEY, RoomChatState, RoomMemberRole, RoomRole, RoomState, STATE_KEY};
use sc_settings::Settings;

use crate::ui_chat::build::read_slice;

use super::build::{chat_enabled_app, in_room, pay_snap, star_state_of};
use super::state::RoomLocalState;
use super::types::{
    ChatRoomMemberPuckView, ChatRoomMembersView, ChatRoomRulesView, STAR_CAPACITY, STAR_MODERATORS,
};

const SLOW_OPTIONS: [u32; 4] = [0, 5, 15, 30];

pub(crate) fn build_members(store: &Store) -> ChatRoomMembersView {
    let state = read_slice::<RoomState>(store, STATE_KEY).unwrap_or_default();
    if !in_room(state.phase) {
        return ChatRoomMembersView::default();
    }
    let moderation = chat_enabled_app(store) && state.code.is_some();
    let is_host = state.role == Some(RoomRole::Host);
    let self_id = state.self_id.as_deref();
    let star_host = state.perks.star_host;
    let (own_premium, has_trial) = pay_snap(store);
    let star_state = star_state_of(star_host, own_premium);

    let mut moderators_count = 0u32;
    let items: Vec<ChatRoomMemberPuckView> = state
        .members
        .into_iter()
        .map(|m| {
            if m.role == RoomMemberRole::Moderator {
                moderators_count += 1;
            }
            let is_self = self_id.is_some_and(|id| id == m.user_id);
            ChatRoomMemberPuckView {
                user_id: m.user_id,
                name: m.name,
                avatar_url: m.avatar_url,
                online: m.online,
                role: m.role,
                muted: m.muted_until.is_some(),
                is_self,
                star: star_host && m.role == RoomMemberRole::Host,
                actions: if moderation { m.actions } else { None },
            }
        })
        .collect();

    ChatRoomMembersView {
        member_count: items.len().min(u32::MAX as usize) as u32,
        items,
        capacity: state.perks.capacity.min(u32::MAX as usize) as u32,
        star_capacity: STAR_CAPACITY,
        seats_state: state.seats_state,
        star_host,
        star_state,
        has_trial,
        moderators_count,
        mods_max: state.perks.mods_max.min(u32::MAX as usize) as u32,
        star_mods_max: STAR_MODERATORS,
        moderation,
        is_host,
    }
}

pub(crate) fn build_rules(store: &Store, local: &RoomLocalState, now: Millis) -> ChatRoomRulesView {
    let state = read_slice::<RoomState>(store, STATE_KEY).unwrap_or_default();
    if !in_room(state.phase) {
        return ChatRoomRulesView::default();
    }
    let chat = read_slice::<RoomChatState>(store, CHAT_KEY).unwrap_or_default();
    let settings = read_slice::<Settings>(store, sc_settings::SLICE_KEY).unwrap_or_default();
    let is_host = state.role == Some(RoomRole::Host);
    let star_host = state.perks.star_host;
    let (own_premium, has_trial) = pay_snap(store);
    let star_state = star_state_of(star_host, own_premium);

    let chat_enabled = local
        .pending_chat
        .as_ref()
        .filter(|p| p.until > now)
        .map_or(state.chat_enabled, |p| p.value);
    let links = local
        .pending_links
        .as_ref()
        .filter(|p| p.until > now)
        .map_or(state.links, |p| p.value);
    let slow_mode_s = local
        .pending_slow
        .as_ref()
        .filter(|p| p.until > now)
        .map_or(state.slow_mode_s, |p| p.value);
    let raw_images = local
        .pending_images
        .as_ref()
        .filter(|p| p.until > now)
        .map_or(state.room_images, |p| p.value);
    let room_images = if state.public && raw_images == RoomImages::Members {
        RoomImages::Mods
    } else {
        raw_images
    };
    let image_options = if state.public {
        vec![RoomImages::Mods, RoomImages::Off]
    } else {
        vec![RoomImages::Members, RoomImages::Mods, RoomImages::Off]
    };

    let conv_id = chat.conversation_id.map(|id| id.to_string());
    let bg = conv_id
        .as_deref()
        .and_then(|id| read_slice::<ChatBackdrop>(store, &format!("{BACKDROP_FAMILY}{id}")));
    let (backdrop_preset, backdrop_has_image, backdrop_hidden) = match &state.backdrop {
        Some(RoomBackdrop::Preset { id }) => (Some(id.clone()), false, false),
        Some(RoomBackdrop::Image { .. }) => (None, true, bg.as_ref().is_some_and(|b| b.hidden)),
        None => (None, false, false),
    };

    ChatRoomRulesView {
        chat_enabled,
        links,
        slow_mode_s,
        slow_options: SLOW_OPTIONS.to_vec(),
        room_images,
        image_options,
        images_busy: local.images_busy,
        star_host,
        star_state,
        has_trial,
        is_host,
        crossfade: settings.room_crossfade,
        backdrop_preset,
        backdrop_has_image,
        backdrop_hidden,
        backdrop_can_report: !is_host && backdrop_has_image && conv_id.is_some(),
        backdrop_conv_id: conv_id,
    }
}
