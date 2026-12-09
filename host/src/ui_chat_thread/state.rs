use std::collections::{BTreeSet, HashMap, HashSet};

use sc_app::App;
use sc_chat::{Embed, RoomPreview, UserRef};
use sc_chat_runtime::PublicLogEntry;
use sc_rpc::RpcError;
use uuid::Uuid;

use crate::ui_chat::ChatErrorCode;
use crate::ui_chat::time::classify_chat_error;
use crate::ui_shell::{ToastTone, push_toast};

use super::types::{
    ChatAddMembersMode, ChatDeleteMsgView, ChatInfoTab, ChatLinkConfirmView, ChatSanctionView,
};

#[derive(Default)]
pub(crate) struct ForwardLocal {
    pub from_conv_id: String,
    pub client_id: String,
    pub query: String,
    pub selected: Vec<String>,
    pub busy: bool,
    pub error: Option<ChatErrorCode>,
}

#[derive(Default)]
pub(crate) struct InfoLocal {
    pub conv_id: String,
    pub tab: ChatInfoTab,
    pub invite_busy: bool,
    pub invite_error: Option<ChatErrorCode>,
}

#[derive(Default)]
pub(crate) struct AddMembersLocal {
    pub conv_id: String,
    pub mode: ChatAddMembersMode,
    pub query: String,
    pub picked: Vec<UserRef>,
    pub busy: bool,
    pub error: Option<ChatErrorCode>,
}

#[derive(Default)]
pub(crate) struct ShareLocal {
    pub open: bool,
    pub session: u32,
    pub embed: Option<Embed>,
    pub query: String,
    pub selected: Vec<String>,
    pub busy: bool,
    pub error: Option<ChatErrorCode>,
}

#[derive(Default)]
pub(crate) struct PublicLogLocal {
    pub open: bool,
    pub entries: Vec<PublicLogEntry>,
    pub next: Option<Uuid>,
    pub loading: bool,
    pub failed: bool,
    pub busy: BTreeSet<Uuid>,
}

#[derive(Default)]
pub(crate) struct RoomWatch {
    pub refs: u32,
    pub preview: Option<RoomPreview>,
    pub closed: bool,
    pub loading: bool,
    pub joining: bool,
}

#[derive(Default)]
pub(crate) struct ThreadLocalState {
    pub delete_msg: Option<ChatDeleteMsgView>,
    pub forward: Option<ForwardLocal>,
    pub link_confirm: Option<ChatLinkConfirmView>,
    pub sanction: Option<ChatSanctionView>,
    pub info: Option<InfoLocal>,
    pub add_members: Option<AddMembersLocal>,
    pub share: ShareLocal,
    pub public_log: PublicLogLocal,
    pub rooms: HashMap<String, RoomWatch>,
    pub closed_rooms: HashSet<String>,
    pub has_expiring: bool,
}

pub(crate) fn push_chat_err(app: &App, raw: &str) {
    let key = match classify_chat_error(raw) {
        ChatErrorCode::Unavailable => "chat.error.unavailable",
        ChatErrorCode::RequestLimit => "chat.error.request_limit",
        ChatErrorCode::TooYoung => "chat.error.too_young",
        ChatErrorCode::SendLimited => "chat.error.send_limited",
        ChatErrorCode::SlowMode => "chat.error.slow_mode",
        ChatErrorCode::Busy => "chat.error.busy",
        ChatErrorCode::Offline => "chat.error.offline",
        ChatErrorCode::Disabled => "chat.error.disabled",
        ChatErrorCode::SendPaused => "chat.error.send_paused",
        ChatErrorCode::Muted => "chat.error.muted",
        ChatErrorCode::NotMember => "chat.error.not_member",
        ChatErrorCode::Generic => "chat.error.generic",
    };
    push_toast(app, ToastTone::Bad, key, None);
}

pub(crate) async fn dispatch_chat(
    app: &App,
    method: &str,
    args: impl serde::Serialize,
) -> Result<(), RpcError> {
    if let Err(err) = app.dispatch_args(method, args).await {
        push_chat_err(app, &err.message);
    }
    Ok(())
}
