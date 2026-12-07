use sc_app::Store;
use sc_chat::{ChatPhase, Millis};
use sc_chat_app::{ChatState, STATUS_KEY as CHAT_STATUS_KEY};
use sc_pay::SUBSCRIPTION_KEY;
use sc_rooms::text::{lang_of, share_text};
use sc_rooms::{
    CHAT_KEY, RoomChatLink, RoomChatState, RoomMemberRole, RoomPhase, RoomRole, RoomState,
    STATE_KEY,
};
use sc_settings::Settings;
use scd_settings::PerfMode;
use scd_themes::LOOK_KEY;
use scd_themes::look::LookSlice;
use serde::Deserialize;

use crate::ui_chat::build::read_slice;
use crate::ui_together::{cover_accent_index, resolve_track_cover, valid_cover};

use super::state::RoomLocalState;
use super::types::{
    ChatRoomHeaderView, ChatRoomMutedView, ChatRoomShellView, ChatRoomSleeveView, RoomStarState,
};

#[derive(Default, Deserialize)]
struct PaySubSnap {
    #[serde(default)]
    premium: bool,
    #[serde(default)]
    trial: Option<serde_json::Value>,
}

pub(crate) fn in_room(phase: RoomPhase) -> bool {
    matches!(phase, RoomPhase::Live | RoomPhase::Reconnecting)
}

pub(crate) fn chat_enabled_app(store: &Store) -> bool {
    read_slice::<ChatState>(store, CHAT_STATUS_KEY).is_some_and(|s| s.phase != ChatPhase::Off)
}

pub(crate) fn pay_snap(store: &Store) -> (bool, bool) {
    let snap = read_slice::<PaySubSnap>(store, SUBSCRIPTION_KEY).unwrap_or_default();
    (snap.premium, snap.trial.is_some())
}

pub(crate) fn star_state_of(star_host: bool, own_premium: bool) -> RoomStarState {
    if star_host {
        RoomStarState::Star
    } else if own_premium {
        RoomStarState::Soon
    } else {
        RoomStarState::Free
    }
}

pub(crate) fn left_s(until: Option<Millis>, now: Millis) -> u32 {
    let Some(until) = until else {
        return 0;
    };
    let diff = until.saturating_sub(now);
    if diff <= 0 {
        0
    } else {
        ((diff + 999) / 1000) as u32
    }
}

pub(crate) fn build_shell(
    store: &Store,
    local: &mut RoomLocalState,
    now: Millis,
) -> ChatRoomShellView {
    let state = read_slice::<RoomState>(store, STATE_KEY).unwrap_or_default();
    let chat = read_slice::<RoomChatState>(store, CHAT_KEY).unwrap_or_default();

    if let Some(exit) = chat.exit {
        return ChatRoomShellView {
            active: true,
            exit: Some(exit),
            exit_code: chat.code,
            conv_id: chat.conversation_id.map(|id| id.to_string()),
            link: chat.link,
            purged: chat.purged,
            ..ChatRoomShellView::default()
        };
    }

    if !in_room(state.phase) {
        local.mute_started = None;
        return ChatRoomShellView::default();
    }

    let is_host = state.role == Some(RoomRole::Host);
    let self_id = state.self_id.as_deref();
    let self_member = self_id.and_then(|id| state.members.iter().find(|m| m.user_id == id));
    let is_moderator = self_member.is_some_and(|m| m.role == RoomMemberRole::Moderator);
    let moderation = chat_enabled_app(store) && state.code.is_some();
    let show_thread = chat.link == RoomChatLink::Open && !chat.purged;

    let muted = self_member.and_then(|m| m.muted_until).and_then(|until| {
        if until <= now {
            return None;
        }
        let started = match local.mute_started {
            Some((u, s)) if u == until => s,
            _ => {
                let s = now.min(until - 1);
                local.mute_started = Some((until, s));
                s
            }
        };
        let total = (until - started).max(1) as f64;
        let left = (until - now).max(0) as f64;
        let share_milli = ((left / total).clamp(0.0, 1.0) * 1000.0).round() as u16;
        Some(ChatRoomMutedView {
            until,
            left_s: left_s(Some(until), now),
            share_milli,
        })
    });
    if muted.is_none() {
        local.mute_started = None;
    }

    ChatRoomShellView {
        active: true,
        exit: None,
        exit_code: None,
        conv_id: chat.conversation_id.map(|id| id.to_string()),
        link: chat.link,
        purged: chat.purged,
        show_thread,
        is_host,
        is_moderator,
        moderation,
        can_suggest: moderation && !is_host,
        handoff: chat.handoff,
        muted,
    }
}

pub(crate) fn build_header(
    store: &Store,
    local: &RoomLocalState,
    now: Millis,
) -> ChatRoomHeaderView {
    let state = read_slice::<RoomState>(store, STATE_KEY).unwrap_or_default();
    if !in_room(state.phase) {
        return ChatRoomHeaderView::default();
    }
    let settings = read_slice::<Settings>(store, sc_settings::SLICE_KEY).unwrap_or_default();
    let code = state.code.clone().unwrap_or_default();
    let invite_text = if code.is_empty() {
        String::new()
    } else {
        share_text(lang_of(settings.language), &code)
    };
    let is_host = state.role == Some(RoomRole::Host);
    let moderation = chat_enabled_app(store) && !code.is_empty();
    let host_name = state
        .host_id
        .as_deref()
        .and_then(|id| state.members.iter().find(|m| m.user_id == id))
        .map(|m| m.name.clone())
        .unwrap_or_default();

    let title = match &local.pending_title {
        Some(p) if p.until > now => {
            if p.value.is_empty() {
                None
            } else {
                Some(p.value.clone())
            }
        }
        _ => state.title.clone(),
    };

    ChatRoomHeaderView {
        code,
        invite_text,
        title,
        host_name,
        title_editable: is_host && moderation,
        is_host,
        public: Some(state.public),
        public_busy: local.public_busy,
        moderation,
        ends_on_leave: state.ends_on_leave,
        next_host_name: state.next_host_name,
    }
}

pub(crate) fn build_sleeve(store: &Store) -> ChatRoomSleeveView {
    let state = read_slice::<RoomState>(store, STATE_KEY).unwrap_or_default();
    if !in_room(state.phase) {
        return ChatRoomSleeveView::default();
    }
    let perf_mode =
        read_slice::<LookSlice>(store, LOOK_KEY).map_or(PerfMode::Beauty, |l| l.perf_mode);
    let (blur, bloom) = match perf_mode {
        PerfMode::Beauty => (34, true),
        PerfMode::Medium => (14, true),
        PerfMode::Light => (0, false),
    };
    let custom = valid_cover(state.cover.as_ref(), state.perks.star_host);
    let (cover_raw, accent_index) = if let Some(c) = custom {
        (Some(c.url.clone()), Some(cover_accent_index(c.accent)))
    } else {
        let track_art = state
            .playback
            .as_ref()
            .and_then(|pb| pb.track.as_ref())
            .and_then(resolve_track_cover);
        (track_art, None)
    };
    ChatRoomSleeveView {
        cover_raw,
        accent_index,
        blur,
        bloom,
    }
}
