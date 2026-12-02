use sc_i18n::Lang;
use scd_settings::{DiscordRpcMode, DiscordRpcStatus};

use crate::activity::Party;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prefs {
    pub enabled: bool,
    pub mode: DiscordRpcMode,
    pub status: DiscordRpcStatus,
    pub button: bool,
    pub hide_paused: bool,
    pub lyrics: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackInfo {
    pub title: String,
    pub artist: String,
    pub artwork: Option<String>,
    pub url: Option<String>,
    pub duration_ms: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    pub prefs: Prefs,
    pub lang: Lang,
    pub track: Option<TrackInfo>,
    pub playing: bool,
    pub rate: f64,
    pub pos: f64,
    pub at_ms: i64,
    pub lyric: Option<String>,
    pub party: Option<Party>,
}
