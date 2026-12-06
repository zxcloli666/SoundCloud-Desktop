use sc_app::Store;
use sc_chat::RoomBackdrop;
use sc_rooms::rules::{CODE_LENGTH, normalize_code};
use sc_rooms::{
    CHAT_KEY, OPEN_KEY, OpenRoomItem, RoomChatState, RoomOpenList, RoomPhase, RoomRole, RoomState,
    RoomSync, STATE_KEY, SYNC_KEY,
};
use sc_settings::Settings;

use super::build_live::{
    cover_accent_index, in_room, read_backdrop, read_slice, resolve_track_cover, valid_cover,
};
use super::types::{
    TogetherBackdropKind, TogetherBackdropLock, TogetherBackdropView, TogetherOpenRoomItem,
    TogetherOpenView, TogetherShellView, TogetherView,
};

#[derive(Default)]
pub(crate) struct LocalState {
    pub open: bool,
    pub browse_view: TogetherView,
    pub backdrop_open: bool,
    pub report_open: bool,
    pub open_query: String,
    pub hide_full: bool,
    pub watching_open: bool,
}

pub(crate) fn extract_join_code(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(code) = normalize_code(trimmed) {
        return Some(code);
    }
    if let Some(rest) = trimmed.split("token=").nth(1) {
        let token = rest.split(['&', '#', ' ']).next().unwrap_or("");
        if let Some(code) = normalize_code(token) {
            return Some(code);
        }
    }
    for word in trimmed.split(|ch: char| ch.is_whitespace() || matches!(ch, ':' | ',' | '.' | '/'))
    {
        let clean = word.trim_matches(|ch: char| !ch.is_ascii_alphanumeric() && ch != '-');
        if clean.len() >= CODE_LENGTH
            && let Some(code) = normalize_code(clean)
        {
            return Some(code);
        }
    }
    None
}

pub(crate) fn build_shell(store: &Store, local: &LocalState) -> TogetherShellView {
    let state = read_slice::<RoomState>(store, STATE_KEY);
    let sync = read_slice::<RoomSync>(store, SYNC_KEY);
    let open = read_slice::<RoomOpenList>(store, OPEN_KEY);
    let chat = read_slice::<RoomChatState>(store, CHAT_KEY);
    let settings = read_slice::<Settings>(store, sc_settings::SLICE_KEY);

    let live = in_room(state.phase);
    let view = if live {
        TogetherView::Live
    } else if local.browse_view == TogetherView::OpenRooms && open.available {
        TogetherView::OpenRooms
    } else {
        TogetherView::Start
    };
    TogetherShellView {
        open: local.open,
        view,
        in_room: live,
        connecting: state.phase == RoomPhase::Connecting,
        reconnecting: state.phase == RoomPhase::Reconnecting,
        online_count: sync.online_count.min(u32::MAX as usize) as u32,
        docked: chat.shows_thread,
        error: state.error,
        access: settings.room_access,
        open_available: open.available,
        open_count: open.rooms.len().min(u32::MAX as usize) as u32,
    }
}

fn open_room_view(room: OpenRoomItem) -> TogetherOpenRoomItem {
    let custom_cover = valid_cover(room.cover.as_ref(), room.star_host);
    let cover_raw = custom_cover
        .map(|c| c.url.clone())
        .or_else(|| room.track.as_ref().and_then(|t| t.artwork_url.clone()));
    let cover_accent = custom_cover.map(|c| cover_accent_index(c.accent));
    let backdrop_preset = match room.backdrop {
        Some(RoomBackdrop::Preset { id }) => Some(id),
        _ => None,
    };
    let track_line = room.track.map(|track| match track.artist {
        Some(artist) if !artist.trim().is_empty() => format!("{} · {}", track.title, artist.trim()),
        _ => track.title,
    });
    let listeners = room.listeners.min(u32::MAX as usize) as u32;
    let capacity = room.capacity.min(u32::MAX as usize) as u32;
    let seat_ratio = if capacity == 0 {
        1000
    } else {
        ((u64::from(listeners) * 1000) / u64::from(capacity)).min(1000) as u32
    };
    TogetherOpenRoomItem {
        host_id: room.host_id,
        title: room.title,
        host_name: room.host_name,
        host_avatar_url: room.host_avatar_url,
        track_line,
        cover_raw,
        cover_accent,
        backdrop_preset,
        listeners,
        capacity,
        full: room.full,
        seat_ratio,
        star_host: room.star_host,
    }
}

fn matches_open_query(room: &OpenRoomItem, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    if room.host_name.to_lowercase().contains(needle) {
        return true;
    }
    if room
        .title
        .as_deref()
        .is_some_and(|t| t.to_lowercase().contains(needle))
    {
        return true;
    }
    room.track.as_ref().is_some_and(|track| {
        track.title.to_lowercase().contains(needle)
            || track
                .artist
                .as_deref()
                .is_some_and(|a| a.to_lowercase().contains(needle))
    })
}

pub(crate) fn build_open(store: &Store, local: &LocalState) -> TogetherOpenView {
    let open = read_slice::<RoomOpenList>(store, OPEN_KEY);
    let total_count = open.rooms.len().min(u32::MAX as usize) as u32;
    let needle = local.open_query.trim().to_lowercase();
    let mut filtered: Vec<OpenRoomItem> = open
        .rooms
        .into_iter()
        .filter(|room| !(local.hide_full && room.full))
        .filter(|room| matches_open_query(room, &needle))
        .collect();
    filtered.sort_by(|a, b| {
        a.full
            .cmp(&b.full)
            .then_with(|| b.listeners.cmp(&a.listeners))
            .then_with(|| b.created_at.cmp(&a.created_at))
            .then_with(|| a.host_id.cmp(&b.host_id))
    });
    TogetherOpenView {
        available: open.available,
        loaded: open.loaded,
        loading: open.loading,
        failed: open.failed,
        error: open.error,
        query: local.open_query.clone(),
        hide_full: local.hide_full,
        total_count,
        rooms: filtered.into_iter().map(open_room_view).collect(),
    }
}

pub(crate) fn build_backdrop(store: &Store, local: &LocalState) -> TogetherBackdropView {
    let state = read_slice::<RoomState>(store, STATE_KEY);
    if !in_room(state.phase) {
        return TogetherBackdropView::default();
    }
    let chat = read_slice::<RoomChatState>(store, CHAT_KEY);
    let is_host = state.role == Some(RoomRole::Host);
    let star_host = state.perks.star_host;
    let conv_id = chat.conversation_id.as_ref().map(ToString::to_string);
    let chat_bg = read_backdrop(store, conv_id.as_deref());
    let (active_kind, preset_id, media_id) = match &state.backdrop {
        Some(RoomBackdrop::Preset { id }) => (TogetherBackdropKind::Preset, Some(id.clone()), None),
        Some(RoomBackdrop::Image { media_id }) => (
            TogetherBackdropKind::Image,
            None,
            Some(media_id.to_string()),
        ),
        None => (TogetherBackdropKind::None, None, None),
    };
    let hidden = chat_bg.as_ref().is_some_and(|b| b.hidden);
    let preparing = chat_bg.as_ref().is_some_and(|b| b.preparing);
    let uploading = chat_bg.as_ref().is_some_and(|b| b.upload.is_some());
    let image_src = chat_bg.as_ref().and_then(|b| b.src.clone());
    let cooldown_until = match (
        state.backdrop_cooldown_until,
        chat_bg.as_ref().and_then(|b| b.limited_until),
    ) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    };
    let lock = if !is_host {
        Some(TogetherBackdropLock::Role)
    } else if !star_host {
        Some(TogetherBackdropLock::Star)
    } else if conv_id.is_none() {
        Some(TogetherBackdropLock::Connecting)
    } else {
        None
    };
    let custom_cover = valid_cover(state.cover.as_ref(), star_host);
    let track_cover = state
        .playback
        .as_ref()
        .and_then(|pb| pb.track.as_ref())
        .and_then(resolve_track_cover);
    let room_title = state.title.clone().unwrap_or_else(|| {
        state
            .host_id
            .as_deref()
            .and_then(|id| state.members.iter().find(|m| m.user_id == id))
            .map(|m| m.name.clone())
            .unwrap_or_default()
    });
    TogetherBackdropView {
        open: local.backdrop_open,
        report_open: local.report_open && !is_host && media_id.is_some(),
        active_kind,
        preset_id,
        media_id: media_id.clone(),
        image_src,
        hidden,
        preparing,
        uploading,
        conversation_id: conv_id,
        star_host,
        can_edit: lock.is_none(),
        can_report: !is_host && media_id.is_some(),
        lock,
        cooldown_until,
        cover_raw: custom_cover.map(|c| c.url.clone()).or(track_cover),
        cover_accent: custom_cover.map(|c| cover_accent_index(c.accent)),
        room_title,
        member_count: state.members.len().min(u32::MAX as usize) as u32,
        error: state.error,
    }
}
