use sc_netcheck::model::{TargetId, Verdict};
use sc_netcheck::{CutPlan, DpiAdvice, ManualStep, RelayRoute, Tone, VpnProbeInfo, VpnReferralItem};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum NetCheckChipTone {
    Amber,
    Sky,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum NetCheckChipKind {
    Dpi,
    TimestampsOff,
    Proxy,
    Vpn,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct NetCheckChip {
    pub key: String,
    pub tone: NetCheckChipTone,
    pub kind: NetCheckChipKind,
    pub name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct NetCheckRow {
    pub id: TargetId,
    pub node: Option<String>,
    pub host: String,
    pub cells: [Tone; 4],
    pub cell_titles: [String; 4],
    pub volume_tone: Tone,
    pub volume_title: String,
    pub total_ms: Option<u32>,
    pub speed: Option<String>,
    pub route: Option<RelayRoute>,
    pub vpn: Option<VpnProbeInfo>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct NetCheckManual {
    pub os_windows: bool,
    pub host: String,
    pub steps: Vec<ManualStep>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct NetCheckUi {
    pub open: bool,
    pub running: bool,
    pub failed: bool,
    pub has_report: bool,
    pub verdict: Verdict,
    pub settled: bool,
    pub worth_sending: bool,
    pub title: String,
    pub hint: String,
    #[ts(type = "number | null")]
    pub checked_at_ms: Option<u64>,
    pub chips: Vec<NetCheckChip>,
    pub fix_command: Option<String>,
    pub fix_admin: bool,
    pub dpi_advice: Option<DpiAdvice>,
    pub cut_plan: Option<CutPlan>,
    pub targets: Vec<NetCheckRow>,
    pub manual: Option<NetCheckManual>,
    pub referrals: Vec<VpnReferralItem>,
}
