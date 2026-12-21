use sc_chat::{ConvId, MineOrder};
use sc_chat_app::ChatAttachGate;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatViewerOpenBubbleArg {
    pub conv: ConvId,
    pub client_id: Uuid,
    pub index: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatViewerOpenGalleryArg {
    pub conv: ConvId,
    pub index: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatViewerOpenStorageArg {
    pub media_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatViewerStepArg {
    pub delta: i32,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatViewerSelectArg {
    pub index: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatViewerZoomArg {
    pub zoomed: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatGateOpenArg {
    pub conv: ConvId,
    pub gate: ChatAttachGate,
    pub room_host: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatMediaConvArg {
    pub conv: ConvId,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatUploadIdArg {
    pub id: Uuid,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatUploadIdsArg {
    pub ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatStorageOrderArg {
    pub order: MineOrder,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatStorageOriginArg {
    pub conv: Option<ConvId>,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatStoragePickArg {
    pub id: Uuid,
    pub shift: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatStoragePickBatchArg {
    pub ids: Vec<Uuid>,
    pub replace: bool,
}
