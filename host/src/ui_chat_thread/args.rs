use sc_chat::{ClientId, ConvId, Embed, MemberRole, UserRef};
use sc_chat_app::PublicAction;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::types::{ChatAddMembersMode, ChatInfoTab, ChatSanctionKind};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatMsgTargetArg {
    pub conv: ConvId,
    pub client_id: ClientId,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatMsgDeleteConfirmArg {
    pub for_all: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatQueryArg {
    pub query: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatConvIdArg {
    pub conv: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatLinkOpenArg {
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatInfoOpenArg {
    pub conv: ConvId,
    #[serde(default)]
    pub tab: Option<ChatInfoTab>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatInfoTabArg {
    pub tab: ChatInfoTab,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatAddMembersOpenArg {
    pub conv: ConvId,
    pub mode: ChatAddMembersMode,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatAddMembersToggleArg {
    pub user: UserRef,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatInviteRevokeUiArg {
    pub conv: ConvId,
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatInviteJoinLinkArg {
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatInviteCopyDoneArg {
    pub ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatThreadTtlArg {
    pub conv: ConvId,
    pub ttl: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatMemberRoleUiArg {
    pub conv: ConvId,
    pub user_id: String,
    pub role: MemberRole,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatMemberRemoveUiArg {
    pub conv: ConvId,
    pub user_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatMsgReactUiArg {
    pub conv: ConvId,
    pub client_id: ClientId,
    pub emoji: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatMsgPinUiArg {
    pub conv: ConvId,
    pub client_id: ClientId,
    pub pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatSanctionOpenArg {
    pub conv: ConvId,
    pub user_id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub kind: ChatSanctionKind,
    #[serde(default)]
    pub seconds: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatSanctionSubmitArg {
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatPublicQuickModArg {
    pub user_id: String,
    pub name: String,
    pub action: PublicAction,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatPublicLogLiftArg {
    pub entry_id: Uuid,
    pub user_id: String,
    pub name: String,
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatShareOpenEmbedArg {
    pub embed: Embed,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatShareOpenUrnArg {
    pub urn: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatShareSendArg {
    #[serde(default)]
    pub comment: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatEmbedPlayTrackArg {
    pub embed: Embed,
    #[serde(default)]
    #[ts(type = "number | null")]
    pub at_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatEmbedQueueTrackArg {
    pub embed: Embed,
    pub next: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatEmbedPlayPlaylistArg {
    pub embed: Embed,
    #[serde(default)]
    pub track_urn: Option<String>,
    #[serde(default)]
    pub shuffle: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatEmbedUrnArg {
    pub urn: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatEmbedCodeArg {
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatEmbedWatchRoomArg {
    pub code: String,
    pub active: bool,
}
