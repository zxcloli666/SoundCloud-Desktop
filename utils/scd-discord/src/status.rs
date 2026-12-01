use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const SLICE_KEY: &str = "discord.status";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum DiscordStatus {
    #[default]
    Idle,
    Connected,
    Unavailable,
}
