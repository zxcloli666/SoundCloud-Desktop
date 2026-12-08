use sc_i18n::{Lang, text};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayLabels {
    pub show: String,
    pub mini: String,
    pub settings: String,
    pub play_pause: String,
    pub play: String,
    pub pause: String,
    pub prev: String,
    pub next: String,
    pub like: String,
    pub quit: String,
    pub quality: String,
    pub quality_auto: String,
    pub nothing_playing: String,
    pub offline: String,
    pub update: String,
    pub days_short: String,
    pub downloads: String,
    pub sync: String,
    pub sync_error: String,
    pub sleep: String,
    pub sleep_track_end: String,
    pub minutes_short: String,
    pub room: String,
}

impl TrayLabels {
    pub fn for_lang(lang: Lang) -> Self {
        Self {
            show: text(lang, "tray.show"),
            mini: text(lang, "tray.mini"),
            settings: text(lang, "tray.settings"),
            play_pause: text(lang, "tray.play_pause"),
            play: text(lang, "tray.play"),
            pause: text(lang, "tray.pause"),
            prev: text(lang, "tray.prev"),
            next: text(lang, "tray.next"),
            like: text(lang, "tray.like"),
            quit: text(lang, "tray.quit"),
            quality: text(lang, "tray.quality"),
            quality_auto: text(lang, "tray.quality_auto"),
            nothing_playing: text(lang, "tray.nothing_playing"),
            offline: text(lang, "tray.offline"),
            update: text(lang, "tray.update"),
            days_short: text(lang, "tray.days_short"),
            downloads: text(lang, "tray.downloads"),
            sync: text(lang, "tray.activity_sync"),
            sync_error: text(lang, "tray.activity_sync_error"),
            sleep: text(lang, "tray.activity_sleep"),
            sleep_track_end: text(lang, "tray.sleep_end_of_track"),
            minutes_short: text(lang, "tray.minutes_short"),
            room: text(lang, "tray.activity_room"),
        }
    }

    pub fn play_pause_for(&self, has_track: bool, playing: bool) -> &str {
        if playing {
            &self.pause
        } else if has_track {
            &self.play
        } else {
            &self.play_pause
        }
    }
}

impl Default for TrayLabels {
    fn default() -> Self {
        Self::for_lang(Lang::En)
    }
}
