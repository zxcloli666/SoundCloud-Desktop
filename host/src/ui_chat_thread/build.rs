use std::collections::HashSet;

use sc_app::Store;
use sc_chat::{ConversationKind, MemberRole, MemberState, UserRef};
use sc_chat_app::{
    CONFIG_KEY, CONV_FAMILY, ChatCaps, ChatConv, ChatList, ChatMembers, ChatPublic, LIST_KEY,
    MEMBERS_FAMILY, PUBLIC_KEY,
};
use sc_chat_runtime::PublicLogEntry;
use sc_rooms::{
    CHAT_KEY as ROOM_CHAT_KEY, RoomChatState, RoomPhase, RoomState, STATE_KEY as ROOM_STATE_KEY,
};

use crate::ui_chat::ChatRowTimeView;
use crate::ui_chat::build::read_slice;
use crate::ui_chat::build_devices::{build_people, now_ms};
use crate::ui_chat::time::{row_time_kind, soon_time};

use super::state::ThreadLocalState;
use super::types::{
    ChatAddMembersMode, ChatAddMembersView, ChatForwardView, ChatInfoView, ChatPublicLogRowView,
    ChatPublicLogView, ChatShareTargetView, ChatShareUiView, ChatThreadModalsView,
};

const TTL_OPTIONS: [Option<u32>; 4] = [None, Some(3600), Some(86400), Some(604800)];
const SLOW_MODE_OPTIONS: [u32; 6] = [0, 5, 15, 30, 60, 300];
const PUBLIC_MUTE_OPTIONS: [u32; 3] = [600, 3600, 86400];
const QUICK_EMOJIS: [&str; 7] = ["❤️", "🔥", "😂", "👍", "😮", "😢", "🙏"];

pub(crate) fn default_modals() -> ChatThreadModalsView {
    ChatThreadModalsView {
        public_mute_options: PUBLIC_MUTE_OPTIONS.to_vec(),
        quick_emojis: QUICK_EMOJIS.iter().map(|s| (*s).to_owned()).collect(),
        ..ChatThreadModalsView::default()
    }
}

pub(crate) fn share_targets(
    store: &Store,
    query: &str,
    allow_room_and_public: bool,
) -> Vec<ChatShareTargetView> {
    let needle = query.trim().to_lowercase();
    let list = read_slice::<ChatList>(store, LIST_KEY).unwrap_or_default();
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    if allow_room_and_public
        && let Some(room) = read_slice::<RoomState>(store, ROOM_STATE_KEY)
        && matches!(room.phase, RoomPhase::Live | RoomPhase::Reconnecting)
        && let Some(chat) = read_slice::<RoomChatState>(store, ROOM_CHAT_KEY)
        && let Some(conv_id) = chat.conversation_id
    {
        let id = conv_id.to_string();
        if seen.insert(id.clone()) {
            let title = room.title.clone();
            if needle.is_empty()
                || title
                    .as_deref()
                    .is_some_and(|t| t.to_lowercase().contains(&needle))
            {
                out.push(ChatShareTargetView {
                    id,
                    kind: ConversationKind::Room,
                    title,
                    avatar: None,
                    is_room: true,
                });
            }
        }
    }

    let mut conv_ids: Vec<String> = list.ids.into_iter().map(|id| id.to_string()).collect();
    if allow_room_and_public && let Some(pub_id) = list.public_id {
        let s = pub_id.to_string();
        if !conv_ids.contains(&s) {
            conv_ids.insert(0, s);
        }
    }

    for id in conv_ids {
        if !seen.insert(id.clone()) {
            continue;
        }
        let Some(conv) = read_slice::<ChatConv>(store, &format!("{CONV_FAMILY}{id}")) else {
            continue;
        };
        if conv.state != MemberState::Active || conv.kind == ConversationKind::Room {
            continue;
        }
        if !allow_room_and_public && conv.kind == ConversationKind::Public {
            continue;
        }
        let matches_query = needle.is_empty()
            || conv
                .title
                .as_deref()
                .is_some_and(|t| t.to_lowercase().contains(&needle))
            || (conv.kind == ConversationKind::Saved && "saved".contains(&needle))
            || (conv.kind == ConversationKind::Public && "public".contains(&needle));
        if matches_query {
            out.push(ChatShareTargetView {
                id,
                kind: conv.kind,
                title: conv.title,
                avatar: conv.avatar,
                is_room: false,
            });
        }
    }
    out
}

pub(crate) fn build_modals(store: &Store, local: &ThreadLocalState) -> ChatThreadModalsView {
    let forward = local.forward.as_ref().map(|fwd| ChatForwardView {
        from_conv_id: fwd.from_conv_id.clone(),
        client_id: fwd.client_id.clone(),
        query: fwd.query.clone(),
        targets: share_targets(store, &fwd.query, false),
        selected: fwd.selected.clone(),
        busy: fwd.busy,
        error: fwd.error,
    });
    let info = local.info.as_ref().map(|info| ChatInfoView {
        conv_id: info.conv_id.clone(),
        tab: info.tab,
        invite_busy: info.invite_busy,
        invite_error: info.invite_error,
        ttl_options: TTL_OPTIONS.to_vec(),
        slow_mode_options: SLOW_MODE_OPTIONS.to_vec(),
    });
    let add_members = local.add_members.as_ref().map(|add| {
        let people = build_people(store, &add.query);
        let present: HashSet<String> =
            read_slice::<ChatMembers>(store, &format!("{MEMBERS_FAMILY}{}", add.conv_id))
                .map(|m| {
                    m.list
                        .into_iter()
                        .filter(|member| match add.mode {
                            ChatAddMembersMode::Members => {
                                matches!(member.state, MemberState::Active | MemberState::Invited)
                            }
                            ChatAddMembersMode::Moderator => {
                                member.state == MemberState::Active
                                    && member.role != MemberRole::Member
                            }
                        })
                        .map(|member| member.user_id)
                        .collect()
                })
                .unwrap_or_default();
        let items: Vec<UserRef> = people
            .items
            .into_iter()
            .filter(|u| !present.contains(&u.id))
            .collect();
        let max_members = read_slice::<Option<ChatCaps>>(store, CONFIG_KEY)
            .flatten()
            .map_or(200, |c| c.group_members_max);
        let limit = match add.mode {
            ChatAddMembersMode::Moderator => 1,
            ChatAddMembersMode::Members => max_members.saturating_sub(present.len() as u32),
        };
        ChatAddMembersView {
            conv_id: add.conv_id.clone(),
            mode: add.mode,
            limit,
            query: add.query.clone(),
            picked: add.picked.clone(),
            items,
            searching: people.searching,
            loading: people.loading,
            busy: add.busy,
            error: add.error,
        }
    });
    ChatThreadModalsView {
        delete_msg: local.delete_msg.clone(),
        forward,
        link_confirm: local.link_confirm.clone(),
        sanction: local.sanction.clone(),
        info,
        add_members,
        public_mute_options: PUBLIC_MUTE_OPTIONS.to_vec(),
        quick_emojis: QUICK_EMOJIS.iter().map(|s| (*s).to_owned()).collect(),
    }
}

pub(crate) fn build_share(store: &Store, local: &ThreadLocalState) -> ChatShareUiView {
    let s = &local.share;
    ChatShareUiView {
        open: s.open,
        session: s.session,
        embed: s.embed.clone(),
        query: s.query.clone(),
        targets: if s.open {
            share_targets(store, &s.query, true)
        } else {
            Vec::new()
        },
        selected: s.selected.clone(),
        busy: s.busy,
        error: s.error,
    }
}

fn lifted_later(entries: &[PublicLogEntry], index: usize, entry: &PublicLogEntry) -> bool {
    let Some(target) = entry.user.as_ref().map(|u| u.id.as_str()) else {
        return false;
    };
    let lift_action = match entry.action.as_str() {
        "ban" => "unban",
        "mute" => "unmute",
        _ => return false,
    };
    entries[..index].iter().any(|newer| {
        newer.action == lift_action && newer.user.as_ref().map(|u| u.id.as_str()) == Some(target)
    })
}

pub(crate) fn build_public_log(store: &Store, local: &ThreadLocalState) -> ChatPublicLogView {
    let now = now_ms();
    let is_owner = read_slice::<ChatPublic>(store, PUBLIC_KEY)
        .is_some_and(|p| p.role == Some(MemberRole::Owner));
    let log = &local.public_log;
    let entries = log
        .entries
        .iter()
        .enumerate()
        .map(|(idx, entry)| {
            let active_sanction = match entry.action.as_str() {
                "ban" => true,
                "mute" => entry.until.is_some_and(|u| u > now),
                _ => false,
            };
            let can_lift = is_owner
                && active_sanction
                && entry.user.is_some()
                && !lifted_later(&log.entries, idx, entry);
            ChatPublicLogRowView {
                date: ChatRowTimeView {
                    at: entry.ts,
                    kind: row_time_kind(entry.ts, now),
                },
                until: entry.until.map(|u| soon_time(u, now)),
                can_lift,
                busy: log.busy.contains(&entry.id),
                entry: entry.clone(),
            }
        })
        .collect();
    ChatPublicLogView {
        open: log.open,
        entries,
        has_more: log.next.is_some(),
        loading: log.loading,
        failed: log.failed,
    }
}
