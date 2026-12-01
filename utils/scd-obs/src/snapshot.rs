use sc_i18n::Lang;
use scd_settings::ObsTheme;

use crate::input::{Clock, Input, TrackInfo};
use crate::text;

const DRIFT_MS: f64 = 500.0;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Look {
    pub lang: Lang,
    pub theme: ObsTheme,
    pub progress: bool,
    pub hide_paused: bool,
    pub accent: String,
    pub template: String,
}

#[derive(Debug, Clone)]
pub(crate) struct Snapshot {
    pub track: Option<TrackInfo>,
    pub playing: bool,
    pub clock: Clock,
    pub look: Look,
    pub seq: u64,
}

impl Snapshot {
    pub(crate) fn of(input: &Input, seq: u64) -> Self {
        let prefs = &input.prefs;
        Self {
            track: input.track.clone(),
            playing: input.track.is_some() && input.playing,
            clock: input.clock,
            look: Look {
                lang: input.lang,
                theme: prefs.theme,
                progress: prefs.progress,
                hide_paused: prefs.hide_paused,
                accent: prefs.accent.clone(),
                template: prefs.template.clone(),
            },
            seq,
        }
    }

    pub(crate) fn differs_from(&self, before: &Snapshot) -> bool {
        self.track != before.track
            || self.playing != before.playing
            || self.look != before.look
            || self.track.is_some() && self.timeline_moved(before)
    }

    fn timeline_moved(&self, before: &Snapshot) -> bool {
        let (now, was) = (&self.clock, &before.clock);
        now.rate != was.rate
            || now.running != was.running
            || (now.pos_ms - was.position_at(now.at_ms)).abs() > DRIFT_MS
    }

    pub(crate) fn artwork(&self) -> Option<&str> {
        self.track.as_ref()?.artwork.as_deref()
    }

    pub(crate) fn position_ms(&self, now_ms: u64) -> u64 {
        let position = self.clock.position_at(now_ms).max(0.0);
        let duration = self.track.as_ref().map_or(0, |track| track.duration_ms);
        let position = if duration > 0 {
            position.min(f64::from(duration))
        } else {
            position
        };
        position as u64
    }

    pub(crate) fn text(&self) -> String {
        match &self.track {
            Some(track) if self.playing || !self.look.hide_paused => {
                text::render(&self.look.template, &track.artist, &track.title)
            }
            _ => String::new(),
        }
    }

    pub(crate) fn preview(&self) -> String {
        let (artist, title) = match &self.track {
            Some(track) => (track.artist.clone(), track.title.clone()),
            None => (
                sc_i18n::text(self.look.lang, "obs.sample_artist"),
                sc_i18n::text(self.look.lang, "obs.sample_title"),
            ),
        };
        text::render(&self.look.template, &artist, &title)
    }
}
