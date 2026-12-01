use sc_i18n::{Lang, text};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayLabels {
    pub show: String,
    pub mini: String,
    pub play_pause: String,
    pub play: String,
    pub pause: String,
    pub prev: String,
    pub next: String,
    pub like: String,
    pub quit: String,
}

impl TrayLabels {
    pub fn for_lang(lang: Lang) -> Self {
        Self {
            show: text(lang, "tray.show"),
            mini: text(lang, "tray.mini"),
            play_pause: text(lang, "tray.play_pause"),
            play: text(lang, "tray.play"),
            pause: text(lang, "tray.pause"),
            prev: text(lang, "tray.prev"),
            next: text(lang, "tray.next"),
            like: text(lang, "tray.like"),
            quit: text(lang, "tray.quit"),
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
