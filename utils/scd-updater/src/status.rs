use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::flatpak::FlatpakScope;
use crate::kind::InstallKind;

pub const SLICE_KEY: &str = "updater.status";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UpdaterInfo {
    pub os: String,
    pub arch: String,
    pub kind: InstallKind,
    pub self_update: bool,
    pub flatpak_scope: Option<FlatpakScope>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum UpdateError {
    Network,
    Manifest,
    Signature,
    Install,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "name", rename_all = "snake_case")]
pub enum UpdatePhase {
    Idle,
    Checking,
    Available,
    Downloading {
        #[ts(type = "number")]
        done: u64,
        #[ts(type = "number | null")]
        total: Option<u64>,
        stalled: bool,
    },
    Verifying,
    Installing,
    Ready,
    Manual,
    Error {
        kind: UpdateError,
    },
}

impl UpdatePhase {
    pub fn busy(&self) -> bool {
        matches!(
            self,
            Self::Checking
                | Self::Downloading { .. }
                | Self::Verifying
                | Self::Installing
                | Self::Ready
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UpdateAsset {
    pub name: String,
    #[ts(type = "number")]
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ManualUpdate {
    pub hint: String,
    pub download: Option<UpdateAsset>,
    pub page: Option<String>,
    pub downloads: String,
    pub commands: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UpdateRelease {
    pub version: String,
    pub title: Option<String>,
    pub notes: Option<String>,
    pub date: Option<String>,
    #[serde(default)]
    pub force: bool,
    pub manual: ManualUpdate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UpdaterStatus {
    pub info: UpdaterInfo,
    pub phase: UpdatePhase,
    pub release: Option<UpdateRelease>,
    #[ts(type = "number | null")]
    pub checked_at: Option<u64>,
    pub prompt: bool,
    #[serde(default)]
    pub skipped_version: Option<String>,
}
