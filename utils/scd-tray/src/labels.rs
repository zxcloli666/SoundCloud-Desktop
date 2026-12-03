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
        let extra = extra_labels(lang);
        Self {
            show: text(lang, "tray.show"),
            mini: text(lang, "tray.mini"),
            settings: extra.settings.to_owned(),
            play_pause: text(lang, "tray.play_pause"),
            play: text(lang, "tray.play"),
            pause: text(lang, "tray.pause"),
            prev: text(lang, "tray.prev"),
            next: text(lang, "tray.next"),
            like: text(lang, "tray.like"),
            quit: text(lang, "tray.quit"),
            quality: extra.quality.to_owned(),
            quality_auto: extra.quality_auto.to_owned(),
            nothing_playing: extra.nothing_playing.to_owned(),
            offline: extra.offline.to_owned(),
            update: extra.update.to_owned(),
            days_short: extra.days_short.to_owned(),
            downloads: extra.downloads.to_owned(),
            sync: extra.sync.to_owned(),
            sync_error: extra.sync_error.to_owned(),
            sleep: extra.sleep.to_owned(),
            sleep_track_end: extra.sleep_track_end.to_owned(),
            minutes_short: extra.minutes_short.to_owned(),
            room: extra.room.to_owned(),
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

struct ExtraLabels {
    settings: &'static str,
    quality: &'static str,
    quality_auto: &'static str,
    nothing_playing: &'static str,
    offline: &'static str,
    update: &'static str,
    days_short: &'static str,
    downloads: &'static str,
    sync: &'static str,
    sync_error: &'static str,
    sleep: &'static str,
    sleep_track_end: &'static str,
    minutes_short: &'static str,
    room: &'static str,
}

fn extra_labels(lang: Lang) -> ExtraLabels {
    match lang {
        Lang::En => ExtraLabels {
            settings: "Settings...",
            quality: "Quality",
            quality_auto: "Auto",
            nothing_playing: "Nothing playing",
            offline: "Offline",
            update: "Update",
            days_short: "d",
            downloads: "Downloads",
            sync: "Sync",
            sync_error: "Sync error",
            sleep: "Sleep timer",
            sleep_track_end: "End of track",
            minutes_short: "min",
            room: "Room",
        },
        Lang::Ru => ExtraLabels {
            settings: "Настройки...",
            quality: "Качество",
            quality_auto: "Авто",
            nothing_playing: "Ничего не играет",
            offline: "Офлайн",
            update: "Обновить",
            days_short: "дн.",
            downloads: "Офлайн-загрузка",
            sync: "Синхронизация",
            sync_error: "Ошибка синхронизации",
            sleep: "Таймер сна",
            sleep_track_end: "Конец трека",
            minutes_short: "мин",
            room: "Комната",
        },
        Lang::Tr => ExtraLabels {
            settings: "Ayarlar...",
            quality: "Kalite",
            quality_auto: "Otomatik",
            nothing_playing: "Hiçbir şey çalmıyor",
            offline: "Çevrimdışı",
            update: "Güncelle",
            days_short: "gün",
            downloads: "İndirmeler",
            sync: "Eşitleme",
            sync_error: "Eşitleme hatası",
            sleep: "Uyku zamanlayıcı",
            sleep_track_end: "Parça sonu",
            minutes_short: "dk",
            room: "Oda",
        },
        Lang::Ko => ExtraLabels {
            settings: "설정...",
            quality: "음질",
            quality_auto: "자동",
            nothing_playing: "재생 중인 곡 없음",
            offline: "오프라인",
            update: "업데이트",
            days_short: "일",
            downloads: "다운로드",
            sync: "동기화",
            sync_error: "동기화 오류",
            sleep: "취침 타이머",
            sleep_track_end: "곡 종료 시",
            minutes_short: "분",
            room: "룸",
        },
        Lang::Pt => ExtraLabels {
            settings: "Configurações...",
            quality: "Qualidade",
            quality_auto: "Auto",
            nothing_playing: "Nada tocando",
            offline: "Offline",
            update: "Atualizar",
            days_short: "d",
            downloads: "Downloads",
            sync: "Sincronização",
            sync_error: "Erro de sincronização",
            sleep: "Temporizador",
            sleep_track_end: "Fim da faixa",
            minutes_short: "min",
            room: "Sala",
        },
        Lang::Es => ExtraLabels {
            settings: "Ajustes...",
            quality: "Calidad",
            quality_auto: "Auto",
            nothing_playing: "Nada en reproducción",
            offline: "Sin conexión",
            update: "Actualizar",
            days_short: "d",
            downloads: "Descargas",
            sync: "Sincronización",
            sync_error: "Error de sincronización",
            sleep: "Temporizador",
            sleep_track_end: "Fin de pista",
            minutes_short: "min",
            room: "Sala",
        },
        Lang::Fr => ExtraLabels {
            settings: "Paramètres...",
            quality: "Qualité",
            quality_auto: "Auto",
            nothing_playing: "Rien en lecture",
            offline: "Hors ligne",
            update: "Mettre à jour",
            days_short: "j",
            downloads: "Téléchargements",
            sync: "Synchronisation",
            sync_error: "Erreur de synchronisation",
            sleep: "Minuteur",
            sleep_track_end: "Fin du titre",
            minutes_short: "min",
            room: "Salon",
        },
    }
}
