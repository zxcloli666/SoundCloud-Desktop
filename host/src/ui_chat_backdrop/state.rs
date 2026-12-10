use std::collections::{HashMap, HashSet};

use sc_chat::Millis;
use uuid::Uuid;

use super::presets::BackdropLuminance;
use super::types::{BackdropDialogKind, BackdropReportPhase};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RawProblem {
    pub code: String,
    pub from_stored: bool,
    pub until: Option<Millis>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RetryAction {
    Preset(Option<String>),
    Pick,
    Stored { source: String, media_id: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PendingChoice {
    pub key: String,
    pub prev_key: String,
    pub until: Millis,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FailedImage {
    pub media_id: String,
    pub retry_at: Millis,
}

#[derive(Default)]
pub(crate) struct BackdropLocalState {
    pub dialog: Option<BackdropDialogKind>,
    pub scope: Option<String>,
    pub stored_open: bool,
    pub pending: HashMap<String, PendingChoice>,
    pub limited: HashMap<String, Millis>,
    pub problem: Option<RawProblem>,
    pub last_action: Option<RetryAction>,
    pub failed_imgs: HashMap<String, FailedImage>,
    pub img_attempts: HashMap<String, u32>,
    pub luminance: HashMap<Uuid, BackdropLuminance>,
    pub luminance_inflight: HashSet<Uuid>,
    pub peer_ready: HashMap<String, bool>,
    pub peer_inflight: HashSet<String>,
    pub report_media_id: Option<String>,
    pub report_phase: BackdropReportPhase,
    pub report_error: Option<String>,
    pub tracked_convs: HashSet<String>,
    pub last_account: Option<String>,
}
