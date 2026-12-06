use sc_app::Store;
use sc_chat::{ChatPhase, RoomBackdrop, RoomCover};
use sc_chat_app::{BACKDROP_FAMILY, ChatBackdrop, ChatState, STATUS_KEY as CHAT_STATUS_KEY};
use sc_model::Track;
use sc_model::display::{artist_display, track_display};
use sc_rooms::text::{lang_of, share_text};
use sc_rooms::{
    CHAT_KEY, RoomChatState, RoomMemberRole, RoomPhase, RoomPlaybackStatus, RoomRole, RoomState,
    RoomSync, RoomSyncStats, STATE_KEY, SYNC_KEY,
};
use sc_settings::Settings;
use serde::de::DeserializeOwned;

use super::types::{
    TogetherLiveView, TogetherMemberItem, TogetherMembersView, TogetherSyncView, TogetherTrackView,
};

const COVER_ACCENT_COUNT: u8 = 8;

pub(crate) fn read_slice<T: DeserializeOwned + Default>(store: &Store, key: &str) -> T {
    store
        .get(key)
        .and_then(|s| serde_json::from_value::<T>((*s.value).clone()).ok())
        .unwrap_or_default()
}

pub(crate) fn read_backdrop(store: &Store, conv_id: Option<&str>) -> Option<ChatBackdrop> {
    let conv_id = conv_id?;
    let key = format!("{BACKDROP_FAMILY}{conv_id}");
    store
        .get(&key)
        .and_then(|s| serde_json::from_value::<ChatBackdrop>((*s.value).clone()).ok())
}

pub(crate) fn chat_enabled_app(store: &Store) -> bool {
    read_slice::<ChatState>(store, CHAT_STATUS_KEY).phase != ChatPhase::Off
}

pub(crate) fn cover_accent_index(accent: u8) -> u8 {
    if accent < COVER_ACCENT_COUNT {
        accent
    } else {
        0
    }
}

pub(crate) fn valid_cover(cover: Option<&RoomCover>, star_host: bool) -> Option<&RoomCover> {
    if !star_host {
        return None;
    }
    cover.filter(|c| !c.url.trim().is_empty())
}

pub(crate) fn resolve_track_cover(track: &Track) -> Option<String> {
    track
        .artwork_url
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            track
                .user
                .avatar_url
                .as_deref()
                .filter(|s| !s.trim().is_empty())
        })
        .map(str::to_owned)
}

fn resolve_track_title(track: &Track) -> Option<String> {
    let display = track_display(track);
    let trimmed = display.title.trim();
    if !trimmed.is_empty() {
        return Some(trimmed.to_owned());
    }
    let fallback = track.title.trim();
    (!fallback.is_empty()).then(|| fallback.to_owned())
}

fn resolve_track_artist(track: &Track) -> Option<String> {
    let display = artist_display(track);
    let trimmed = display.primary.trim();
    if !trimmed.is_empty() {
        return Some(trimmed.to_owned());
    }
    let fallback = track.user.username.trim();
    (!fallback.is_empty()).then(|| fallback.to_owned())
}

pub(crate) fn in_room(phase: RoomPhase) -> bool {
    matches!(phase, RoomPhase::Live | RoomPhase::Reconnecting)
}

pub(crate) fn format_drift(drift_ms: i64, nudging: bool) -> Option<String> {
    if !nudging && drift_ms.abs() < 150 {
        return None;
    }
    let sign = if drift_ms >= 0 { "+" } else { "-" };
    let abs = drift_ms.unsigned_abs();
    if abs >= 1000 {
        let secs = abs as f64 / 1000.0;
        Some(format!("{sign}{secs:.1}s"))
    } else {
        Some(format!("{sign}{abs}ms"))
    }
}

pub(crate) fn build_live(store: &Store) -> TogetherLiveView {
    let state = read_slice::<RoomState>(store, STATE_KEY);
    if !in_room(state.phase) {
        return TogetherLiveView::default();
    }
    let chat = read_slice::<RoomChatState>(store, CHAT_KEY);
    let settings = read_slice::<Settings>(store, sc_settings::SLICE_KEY);
    let code = state.code.clone().unwrap_or_default();
    let invite_text = if code.is_empty() {
        String::new()
    } else {
        share_text(lang_of(settings.language), &code)
    };
    let is_host = state.role == Some(RoomRole::Host);
    let star_host = state.perks.star_host;
    let custom_cover = valid_cover(state.cover.as_ref(), star_host);
    let conv_id = chat.conversation_id.as_ref().map(ToString::to_string);
    let chat_bg = read_backdrop(store, conv_id.as_deref());
    let (backdrop_preset, backdrop_has_image, backdrop_image_src, backdrop_hidden) =
        match &state.backdrop {
            Some(RoomBackdrop::Preset { id }) => (Some(id.clone()), false, None, false),
            Some(RoomBackdrop::Image { .. }) => {
                let hidden = chat_bg.as_ref().is_some_and(|b| b.hidden);
                let src = if hidden {
                    None
                } else {
                    chat_bg.as_ref().and_then(|b| b.src.clone())
                };
                (None, true, src, hidden)
            }
            None => (None, false, None, false),
        };
    TogetherLiveView {
        active: true,
        code,
        title: state.title,
        is_host,
        public: state.public,
        ends_on_leave: state.ends_on_leave,
        next_host_name: state.next_host_name,
        invite_text,
        crossfade: settings.room_crossfade,
        moderation_enabled: chat_enabled_app(store),
        chat_enabled: state.chat_enabled,
        links: state.links,
        slow_mode_s: state.slow_mode_s,
        room_images: state.room_images,
        star_host,
        capacity: state.perks.capacity.min(u32::MAX as usize) as u32,
        mods_max: state.perks.mods_max.min(u32::MAX as usize) as u32,
        cover_raw: custom_cover.map(|c| c.url.clone()),
        cover_accent: custom_cover.map(|c| cover_accent_index(c.accent)),
        backdrop_preset,
        backdrop_image_src,
        backdrop_has_image,
        backdrop_hidden,
    }
}

pub(crate) fn build_track(store: &Store) -> TogetherTrackView {
    let state = read_slice::<RoomState>(store, STATE_KEY);
    if !in_room(state.phase) {
        return TogetherTrackView::default();
    }
    let host_name = state
        .host_id
        .as_deref()
        .and_then(|host_id| {
            state
                .members
                .iter()
                .find(|m| m.user_id == host_id)
                .map(|m| m.name.clone())
        })
        .unwrap_or_default();
    let is_host = state.role == Some(RoomRole::Host);
    let Some(pb) = state.playback else {
        return TogetherTrackView {
            host_name,
            is_host,
            status: RoomPlaybackStatus::Idle,
            ..TogetherTrackView::default()
        };
    };
    let track = pb.track.as_ref();
    TogetherTrackView {
        host_name,
        is_host,
        status: pb.status,
        urn: pb.track_urn,
        title: track.and_then(resolve_track_title),
        artist: track.and_then(resolve_track_artist),
        cover_raw: track.and_then(resolve_track_cover),
    }
}

pub(crate) fn build_members(store: &Store) -> TogetherMembersView {
    let state = read_slice::<RoomState>(store, STATE_KEY);
    if !in_room(state.phase) {
        return TogetherMembersView::default();
    }
    let moderation_enabled = chat_enabled_app(store);
    let self_id = state.self_id.as_deref();
    let has_track = state
        .playback
        .as_ref()
        .and_then(|pb| pb.track_urn.as_deref())
        .is_some();
    let items: Vec<TogetherMemberItem> = state
        .members
        .into_iter()
        .map(|member| {
            let is_self = self_id.is_some_and(|id| id == member.user_id);
            let show_ready = member.online && member.role != RoomMemberRole::Host && has_track;
            let actions = if moderation_enabled {
                member.actions
            } else {
                None
            };
            TogetherMemberItem {
                user_id: member.user_id,
                name: member.name,
                avatar_url: member.avatar_url,
                online: member.online,
                ready: member.ready,
                show_ready,
                role: member.role,
                is_self,
                muted: member.muted_until.is_some(),
                actions,
            }
        })
        .collect();
    TogetherMembersView {
        total: items.len().min(u32::MAX as usize) as u32,
        online_count: state.online_count.min(u32::MAX as usize) as u32,
        capacity: state.perks.capacity.min(u32::MAX as usize) as u32,
        seats_state: state.seats_state,
        moderation_enabled,
        star_host: state.perks.star_host,
        items,
    }
}

pub(crate) fn build_sync(store: &Store, stats: RoomSyncStats) -> TogetherSyncView {
    let sync = read_slice::<RoomSync>(store, SYNC_KEY);
    let Some(badge) = sync.badge else {
        return TogetherSyncView::default();
    };
    TogetherSyncView {
        visible: in_room(sync.phase),
        tone: badge.tone,
        kind: badge.kind,
        count: badge.count.min(u32::MAX as usize) as u32,
        drift_ms: stats.drift_ms,
        nudging: stats.nudging,
        drift_text: format_drift(stats.drift_ms, stats.nudging),
    }
}

#[cfg(test)]
mod tests {
    use sc_chat::ChatPhase;
    use sc_chat_app::ChatState;

    use super::cover_accent_index;

    #[test]
    fn typed_chat_state_and_cover_accent_bounds() {
        let off: ChatState =
            serde_json::from_value(serde_json::to_value(ChatState::default()).unwrap()).unwrap();
        assert_eq!(off.phase, ChatPhase::Off);
        let ready = ChatState {
            phase: ChatPhase::Ready,
            ..ChatState::default()
        };
        let parsed: ChatState =
            serde_json::from_value(serde_json::to_value(&ready).unwrap()).unwrap();
        assert_ne!(parsed.phase, ChatPhase::Off);
        assert_eq!(cover_accent_index(5), 5);
        assert_eq!(cover_accent_index(8), 0);
    }
}
