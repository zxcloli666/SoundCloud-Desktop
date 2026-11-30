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
            play: play_label(lang).to_owned(),
            pause: pause_label(lang).to_owned(),
            prev: text(lang, "tray.prev"),
            next: text(lang, "tray.next"),
            like: like_label(lang).to_owned(),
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

fn play_label(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Play",
        Lang::Ru => "Слушать",
        Lang::Tr => "Çal",
        Lang::Ko => "재생",
        Lang::Pt => "Reproduzir",
        Lang::Es => "Reproducir",
        Lang::Fr => "Lire",
    }
}

fn pause_label(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Pause",
        Lang::Ru => "Пауза",
        Lang::Tr => "Duraklat",
        Lang::Ko => "일시정지",
        Lang::Pt => "Pausar",
        Lang::Es => "Pausa",
        Lang::Fr => "Pause",
    }
}

fn like_label(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Like",
        Lang::Ru => "Лайкнуть",
        Lang::Tr => "Beğen",
        Lang::Ko => "좋아요",
        Lang::Pt => "Curtir",
        Lang::Es => "Me gusta",
        Lang::Fr => "J'aime",
    }
}
