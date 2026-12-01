use std::path::PathBuf;

use sc_i18n::Lang;
use scd_settings::ObsTheme;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Prefs {
    pub server: bool,
    pub port: u16,
    pub txt: Option<PathBuf>,
    pub template: String,
    pub theme: ObsTheme,
    pub progress: bool,
    pub hide_paused: bool,
    pub accent: String,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TrackInfo {
    pub title: String,
    pub artist: String,
    pub url: Option<String>,
    pub artwork: Option<String>,
    pub duration_ms: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Clock {
    pub pos_ms: f64,
    pub at_ms: u64,
    pub rate: f64,
    pub running: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Input {
    pub prefs: Prefs,
    pub lang: Lang,
    pub track: Option<TrackInfo>,
    pub playing: bool,
    pub clock: Clock,
}

impl Clock {
    pub(crate) fn position_at(&self, now_ms: u64) -> f64 {
        if !self.running {
            return self.pos_ms;
        }
        self.pos_ms + now_ms.saturating_sub(self.at_ms) as f64 * self.rate
    }
}
