use sc_chat::{ConvId, DeleteScope, ReportReason, UserRef};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::types_actions::{ChatAlertActionKind, ChatDeviceActionKind, ChatRequestAction};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatMuteHoursArg {
    pub conv: ConvId,
    pub hours: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatQuickReplyArg {
    pub conv: ConvId,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatPeopleQueryArg {
    pub query: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatReportOpenArg {
    pub conv: String,
    pub name: String,
    pub user_id: Option<String>,
    #[ts(type = "number")]
    pub seq_from: i64,
    #[ts(type = "number")]
    pub seq_to: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatReportSubmitArg {
    pub conv: ConvId,
    pub reason: ReportReason,
    pub comment: Option<String>,
    pub also_block: bool,
    pub user_id: Option<String>,
    #[ts(type = "number")]
    pub seq_from: i64,
    #[ts(type = "number")]
    pub seq_to: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatDirectArg {
    pub user_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatDeleteConfirmArg {
    pub conv: ConvId,
    pub scope: DeleteScope,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatNewToggleArg {
    pub user: UserRef,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatNewCreateArg {
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatDeviceActArg {
    pub id: String,
    pub kind: ChatDeviceActionKind,
    pub is_current: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatAlertActArg {
    pub id: String,
    pub kind: ChatAlertActionKind,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatMountArg {
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatNewsActArg {
    pub item_id: String,
    pub action_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatRequestActArg {
    pub conv: ConvId,
    pub action: ChatRequestAction,
}
