use sc_model::UserProfile;
use serde::Serialize;
use ts_rs::TS;

use crate::recovery::{RecoveryPhase, RecoveryReason, RenewFailure};

#[derive(Clone, Debug, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct AuthSession {
    pub logged_in: bool,
    pub validated: bool,
    pub user: Option<UserProfile>,
    pub premium: bool,
    pub recovery: RecoveryView,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct RecoveryView {
    pub phase: RecoveryPhase,
    pub reason: RecoveryReason,
    pub busy: bool,
    pub failure: Option<RenewFailure>,
    pub signed_in_at: u64,
}
