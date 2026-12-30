use sc_app::{App, Store};
use sc_chat::{ChatPhase, ConversationKind, MemberRole, is_star_chat};
use sc_chat_app::{
    BADGE_KEY, CONFIG_KEY, CONV_FAMILY, ChatBadge, ChatCaps, ChatConv, ChatGate, ChatList,
    ChatState, ChatStorage, ChatToast, LIST_KEY, STATUS_KEY, STORAGE_KEY, TOASTS_KEY,
};
use sc_chat_runtime::DeviceLimit;
use sc_link::{Link, LoginError, LoginErrorKind, LoginPhase, ProviderPhase};
use sc_news::{CHANNEL_KEY as NEWS_CHANNEL_KEY, NewsChannelSlice};
use sc_rooms::{
    CHAT_KEY as ROOM_CHAT_KEY, RoomChatState, RoomPhase, RoomState, STATE_KEY as ROOM_STATE_KEY,
};
use scd_chat::{DOCK_KEY, DockLayout};
use serde::de::DeserializeOwned;

use super::build_devices::now_ms;
use super::state::LocalState;
use super::time::soon_time;
use super::types::{
    ChatBadgeUiView, ChatDeleteTargetView, ChatDesktopOs, ChatDockUiView, ChatListUiView,
    ChatModalsUiView, ChatNewChatUiView, ChatReloginUiView, ChatShellUiView, ChatToastsUiView,
};

pub(crate) const GROUP_MEMBERS_DEFAULT: u32 = 200;
const TEXT_MAX_DEFAULT: u32 = 4096;

pub(crate) fn read_slice<T: DeserializeOwned>(store: &Store, key: &str) -> Option<T> {
    let slice = store.get(key)?;
    serde_json::from_value((*slice.value).clone()).ok()
}

pub(crate) fn group_members_max(store: &Store) -> u32 {
    read_slice::<Option<ChatCaps>>(store, CONFIG_KEY)
        .flatten()
        .map_or(GROUP_MEMBERS_DEFAULT, |c| c.group_members_max)
}

fn holds_local_store(phase: ChatPhase) -> bool {
    !matches!(
        phase,
        ChatPhase::Off
            | ChatPhase::SignedOut
            | ChatPhase::Unbound
            | ChatPhase::BoundOther
            | ChatPhase::Revoked
            | ChatPhase::KeychainDenied
            | ChatPhase::KeychainUnavailable
    )
}

fn settings_shown(status: &ChatState) -> bool {
    if status.shown {
        return true;
    }
    matches!(
        status.gate,
        ChatGate::Keychain | ChatGate::Relogin | ChatGate::Revoked | ChatGate::Limit
    )
}

fn room_live(phase: RoomPhase) -> bool {
    matches!(phase, RoomPhase::Live | RoomPhase::Reconnecting)
}

pub(crate) fn build_shell(store: &Store, local: &LocalState) -> ChatShellUiView {
    let status = read_slice::<ChatState>(store, STATUS_KEY).unwrap_or_default();
    let caps = read_slice::<Option<ChatCaps>>(store, CONFIG_KEY).flatten();
    let list = read_slice::<ChatList>(store, LIST_KEY).unwrap_or_default();
    let news = read_slice::<NewsChannelSlice>(store, NEWS_CHANNEL_KEY);
    let storage = read_slice::<ChatStorage>(store, STORAGE_KEY).unwrap_or_default();
    let room_state = read_slice::<RoomState>(store, ROOM_STATE_KEY);
    let room_chat = read_slice::<RoomChatState>(store, ROOM_CHAT_KEY);

    let news_total = news.as_ref().map_or(0, |ch| ch.total);
    let nav_visible = status.shown || news_total > 0;

    let (room_code, room_title) = match room_state.filter(|s| room_live(s.phase)) {
        Some(room) => {
            let title = room.title.clone().or_else(|| {
                room.host_id
                    .as_deref()
                    .and_then(|id| room.members.iter().find(|m| m.user_id == id))
                    .map(|m| m.name.clone())
            });
            (room.code, title)
        }
        None => match room_chat.as_ref().filter(|c| c.exit.is_some()) {
            Some(exited) => (exited.code.clone(), None),
            None => (None, None),
        },
    };
    let room_conv_id = room_chat
        .filter(|_| room_code.is_some())
        .and_then(|c| c.conversation_id)
        .map(|id| id.to_string());
    let room_unread = room_conv_id
        .as_deref()
        .and_then(|id| read_slice::<ChatConv>(store, &format!("{CONV_FAMILY}{id}")))
        .map_or(0, |c| c.unread);

    let (storage_used, storage_quota) = if storage.quota > 0 {
        (storage.used, storage.quota)
    } else if let Some(media) = caps.as_ref().map(|c| &c.media) {
        (media.used, media.quota)
    } else {
        (0, 0)
    };
    let storage_full = storage_quota > 0 && storage_used >= storage_quota;
    let device_limit_soon = match &status.device_limit {
        Some(DeviceLimit::Daily { opens_by }) => Some(soon_time(*opens_by, now_ms())),
        _ => None,
    };

    ChatShellUiView {
        shown: status.shown,
        nav_visible,
        settings_shown: settings_shown(&status),
        holds_local_store: holds_local_store(status.phase),
        phase: status.phase,
        gate: status.gate,
        user: status.user,
        device: status.device.map(|d| d.to_string()),
        tier: status.tier,
        online: status.online,
        send_paused: status.send_paused,
        key_storage: status.key_storage,
        reset_plan: status.reset_plan,
        device_limit: status.device_limit,
        device_limit_soon,
        checking: status.checking,
        os: ChatDesktopOs::current(),
        group_members_max: caps
            .as_ref()
            .map_or(GROUP_MEMBERS_DEFAULT, |c| c.group_members_max),
        text_max: caps.as_ref().map_or(TEXT_MAX_DEFAULT, |c| c.text_max),
        media_enabled: caps.as_ref().is_some_and(|c| c.media.enabled),
        public_id: list.public_id.map(|id| id.to_string()),
        room_code,
        room_title,
        room_conv_id,
        room_unread,
        storage_used,
        storage_quota,
        storage_full,
        news_busy_item: local.news_busy_item.clone(),
        news_busy_action: local.news_busy_action.clone(),
    }
}

pub(crate) fn build_badge(store: &Store) -> ChatBadgeUiView {
    let badge = read_slice::<ChatBadge>(store, BADGE_KEY).unwrap_or_default();
    ChatBadgeUiView {
        count: badge.count,
        mention: badge.mention,
        unread: badge.unread,
        requests: badge.requests,
        label: badge.label,
    }
}

pub(crate) fn build_dock(store: &Store) -> ChatDockUiView {
    let dock = read_slice::<DockLayout>(store, DOCK_KEY).unwrap_or_default();
    ChatDockUiView {
        hotkey: dock.hotkey,
        default_hotkey: DockLayout::default().hotkey,
        dock_open: dock.dock_open,
        dock_width: dock.dock_width,
        tabs: dock.tabs.into_iter().map(|id| id.to_string()).collect(),
        active: dock.active,
        owner: dock.owner,
    }
}

pub(crate) fn build_list(store: &Store, local: &LocalState) -> ChatListUiView {
    let list = read_slice::<ChatList>(store, LIST_KEY).unwrap_or_default();
    let news = read_slice::<NewsChannelSlice>(store, NEWS_CHANNEL_KEY);
    ChatListUiView {
        filter: list.filter,
        ids: list.ids.into_iter().map(|id| id.to_string()).collect(),
        more: list.more,
        loading: list.loading,
        requests: list.requests.into_iter().map(|id| id.to_string()).collect(),
        busy_requests: local.busy_requests.iter().cloned().collect(),
        public_id: list.public_id.map(|id| id.to_string()),
        news_visible: news.is_some_and(|ch| ch.total > 0),
    }
}

pub(crate) fn build_relogin(app: &App, local: &LocalState) -> ChatReloginUiView {
    let link = app.state::<Link>();
    let provider = link.provider().view();
    if provider.mode.as_deref() == Some("relogin") && provider.phase != ProviderPhase::Idle {
        let phase = match provider.phase {
            ProviderPhase::Starting => LoginPhase::Starting,
            ProviderPhase::Waiting => LoginPhase::Waiting,
            ProviderPhase::Done => LoginPhase::Done,
            ProviderPhase::MergePending | ProviderPhase::Conflict => LoginPhase::Failed,
            ProviderPhase::Failed => {
                if provider.keychain.is_some() {
                    LoginPhase::Keychain
                } else {
                    LoginPhase::Failed
                }
            }
            ProviderPhase::Idle => LoginPhase::Idle,
        };
        let error = provider
            .login_error
            .or_else(|| {
                provider.error.map(|m| LoginError {
                    kind: LoginErrorKind::Failed,
                    message: Some(m),
                    retry_after_s: None,
                })
            })
            .or_else(|| {
                matches!(
                    provider.phase,
                    ProviderPhase::MergePending | ProviderPhase::Conflict
                )
                .then(|| LoginError {
                    kind: LoginErrorKind::Failed,
                    message: Some(
                        "Sign in with the same account linked to this profile".to_owned(),
                    ),
                    retry_after_s: None,
                })
            });
        return ChatReloginUiView {
            phase,
            stage: None,
            url: provider.url,
            error,
            browser_failed: provider.browser_failed,
            callback_slow: provider.callback_slow,
            sealed: provider.sealed,
            provider: provider.provider,
            keychain: local.keychain.clone(),
        };
    }
    let login = link.login().view();
    ChatReloginUiView {
        phase: login.phase,
        stage: login.stage,
        url: login.url,
        error: login.error,
        browser_failed: login.browser_failed,
        callback_slow: login.callback_slow,
        sealed: login.sealed,
        provider: (login.phase != LoginPhase::Idle).then(|| "soundcloud".to_owned()),
        keychain: local.keychain.clone(),
    }
}

pub(crate) fn build_modals(store: &Store, local: &LocalState) -> ChatModalsUiView {
    let max = group_members_max(store).saturating_sub(1) as usize;
    let picked = local.new_chat_picked.clone();
    let new_chat = ChatNewChatUiView {
        open: local.new_chat_open,
        session: local.new_chat_session,
        is_group: picked.len() > 1,
        full: picked.len() >= max,
        can_submit: !picked.is_empty() && !local.new_chat_busy,
        busy: local.new_chat_busy,
        error: local.new_chat_error,
        picked,
    };
    let delete_target = local.delete_conv.as_deref().and_then(|id| {
        let conv = read_slice::<ChatConv>(store, &format!("{CONV_FAMILY}{id}"))?;
        if is_star_chat(conv.id) {
            return None;
        }
        let can_delete_for_everyone = matches!(conv.kind, ConversationKind::Direct)
            || (matches!(conv.kind, ConversationKind::Group) && conv.role == MemberRole::Owner);
        Some(ChatDeleteTargetView {
            id: conv.id.to_string(),
            title: conv.title,
            kind: conv.kind,
            can_delete_for_everyone,
            busy: local.delete_busy,
            error: local.delete_error,
        })
    });
    ChatModalsUiView {
        new_chat,
        delete_target,
        report_target: local.report_target.clone(),
    }
}

pub(crate) fn build_toasts(store: &Store, local: &LocalState) -> ChatToastsUiView {
    let active_ids: Vec<String> = read_slice::<Vec<ChatToast>>(store, TOASTS_KEY)
        .unwrap_or_default()
        .into_iter()
        .map(|t| t.conv.to_string())
        .collect();
    let replying_conv = local
        .toast_reply_conv
        .clone()
        .filter(|id| active_ids.iter().any(|cur| cur == id));
    ChatToastsUiView {
        busy: replying_conv.is_some() && local.toast_reply_busy,
        error: replying_conv.as_ref().and(local.toast_reply_error),
        replying_conv,
    }
}
