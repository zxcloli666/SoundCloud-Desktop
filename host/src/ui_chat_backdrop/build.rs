use sc_app::Store;
use sc_chat::{ConversationKind, MemberRole, MemberState, Millis};
use sc_chat_app::{
    BACKDROP_FAMILY, CONFIG_KEY, ChatBackdrop, ChatCaps, ChatConv, ChatMembers, ChatState,
    ChatUpload, MEMBERS_FAMILY, STATUS_KEY, UPLOAD_FAMILY,
};
use sc_rooms::{
    CHAT_KEY as ROOM_CHAT_KEY, RoomChatState, RoomPhase, RoomState, STATE_KEY as ROOM_STATE_KEY,
};
use scd_settings::PerfMode;
use scd_themes::LOOK_KEY;
use scd_themes::look::{LookSlice, ResolvedScheme};
use uuid::Uuid;

use crate::ui_chat::build::read_slice;

use super::state::BackdropLocalState;
use super::types::{BackdropAccess, BackdropScene};

pub(crate) const PENDING_MS: Millis = 8_000;
pub(crate) const RETRY_IMG_MS: Millis = 30_000;
pub(crate) const RETRY_IMG_FIRST_MS: Millis = 2_000;

pub(crate) fn img_retry_delay(attempts: u32) -> Millis {
    RETRY_IMG_FIRST_MS
        .saturating_mul(1 << attempts.min(8))
        .min(RETRY_IMG_MS)
}

pub(crate) fn look_slice(store: &Store) -> Option<LookSlice> {
    read_slice::<LookSlice>(store, LOOK_KEY)
}

pub(crate) fn active_scheme(store: &Store) -> ResolvedScheme {
    look_slice(store).map_or(ResolvedScheme::Dark, |l| l.scheme)
}

pub(crate) fn motion_fps(store: &Store) -> u8 {
    match look_slice(store).map_or(PerfMode::Beauty, |l| l.perf_mode) {
        PerfMode::Beauty => 30,
        PerfMode::Medium => 15,
        PerfMode::Light => 0,
    }
}

pub(crate) fn media_star(store: &Store) -> bool {
    read_slice::<Option<ChatCaps>>(store, CONFIG_KEY)
        .flatten()
        .is_some_and(|caps| caps.media.star)
}

pub(crate) fn self_user_id(store: &Store) -> Option<String> {
    read_slice::<ChatState>(store, STATUS_KEY).and_then(|s| s.user)
}

pub(crate) fn room_live(phase: RoomPhase) -> bool {
    matches!(phase, RoomPhase::Live | RoomPhase::Reconnecting)
}

pub(crate) fn room_conv_id(store: &Store) -> Option<String> {
    let state = read_slice::<RoomState>(store, ROOM_STATE_KEY)?;
    if !room_live(state.phase) {
        return None;
    }
    read_slice::<RoomChatState>(store, ROOM_CHAT_KEY)
        .and_then(|c| c.conversation_id)
        .map(|id| id.to_string())
}

pub(crate) fn backdrop_of(store: &Store, conv_id: &str) -> Option<ChatBackdrop> {
    read_slice::<ChatBackdrop>(store, &format!("{BACKDROP_FAMILY}{conv_id}"))
}

pub(crate) fn upload_of(store: &Store, id: Option<Uuid>) -> Option<ChatUpload> {
    let id = id?;
    read_slice::<ChatUpload>(store, &format!("{UPLOAD_FAMILY}{id}"))
}

pub(crate) fn has_own_backdrop(kind: ConversationKind) -> bool {
    matches!(
        kind,
        ConversationKind::Direct
            | ConversationKind::Group
            | ConversationKind::Saved
            | ConversationKind::Public
    )
}

pub(crate) fn scene_of(kind: ConversationKind) -> BackdropScene {
    match kind {
        ConversationKind::Room => BackdropScene::Room,
        ConversationKind::Direct | ConversationKind::Unknown => BackdropScene::Direct,
        ConversationKind::Group => BackdropScene::Group,
        ConversationKind::Saved => BackdropScene::Saved,
        ConversationKind::Public => BackdropScene::Public,
    }
}

pub(crate) fn sets_backdrop(conv: &ChatConv) -> bool {
    if conv.state != MemberState::Active || conv.request {
        return false;
    }
    match conv.kind {
        ConversationKind::Direct | ConversationKind::Saved => true,
        ConversationKind::Group | ConversationKind::Public => {
            matches!(conv.role, MemberRole::Owner | MemberRole::Admin)
        }
        ConversationKind::Room | ConversationKind::Unknown => false,
    }
}

pub(crate) fn peer_ready(store: &Store, conv_id: &str, me: Option<&str>) -> Option<bool> {
    let members = read_slice::<ChatMembers>(store, &format!("{MEMBERS_FAMILY}{conv_id}"))?;
    if members.list.is_empty() {
        return None;
    }
    Some(
        members
            .list
            .iter()
            .any(|m| me.is_none_or(|id| m.user_id != id) && m.state == MemberState::Active),
    )
}

pub(crate) fn conv_access(
    store: &Store,
    local: &BackdropLocalState,
    conv: &ChatConv,
) -> BackdropAccess {
    if !sets_backdrop(conv) {
        return BackdropAccess::Role;
    }
    if conv.kind == ConversationKind::Direct {
        let cid = conv.id.to_string();
        let ready = local.peer_ready.get(&cid).copied().or_else(|| {
            let me = self_user_id(store);
            peer_ready(store, &cid, me.as_deref())
        });
        match ready {
            None => return BackdropAccess::Loading,
            Some(false) => return BackdropAccess::Pending,
            Some(true) => {}
        }
    }
    if media_star(store) {
        BackdropAccess::Ready
    } else {
        BackdropAccess::Star
    }
}
