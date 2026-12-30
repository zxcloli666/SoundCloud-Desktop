use sc_i18n::Lang;
use scd_tray::{MenuEntry, MenuItemId, MenuState, TrayLabels, build_menu};

fn base_state() -> MenuState {
    MenuState {
        lang: Lang::En,
        version: "9.1.0".into(),
        has_track: true,
        playing: false,
        liked: false,
        can_like: true,
        now_playing: Some("Nightcall - Kavinsky".into()),
        ..MenuState::default()
    }
}

#[test]
fn rich_menu_structure_has_expected_order_icons_and_quality_submenu() {
    let entries = build_menu(&MenuState {
        star_days: Some(16),
        ..base_state()
    });
    assert_eq!(entries.len(), 19);
    assert_eq!(
        entries[0],
        MenuEntry::Action {
            id: MenuItemId::Status,
            label: "SoundCloud v9.1.0 · STAR (16 d)".into(),
            enabled: false,
            visible: true,
            icon: None,
        }
    );
    assert_eq!(
        entries[1],
        MenuEntry::Action {
            id: MenuItemId::NowPlaying,
            label: "Nightcall - Kavinsky".into(),
            enabled: false,
            visible: true,
            icon: None,
        }
    );
    assert_eq!(entries[2], MenuEntry::Separator);
    assert_eq!(
        entries[3],
        MenuEntry::Action {
            id: MenuItemId::PlayPause,
            label: "Play".into(),
            enabled: true,
            visible: true,
            icon: Some("media-playback-start"),
        }
    );
    assert_eq!(
        entries[4],
        MenuEntry::Action {
            id: MenuItemId::Prev,
            label: "Previous".into(),
            enabled: true,
            visible: true,
            icon: Some("media-skip-backward"),
        }
    );
    assert_eq!(
        entries[5],
        MenuEntry::Action {
            id: MenuItemId::Next,
            label: "Next".into(),
            enabled: true,
            visible: true,
            icon: Some("media-skip-forward"),
        }
    );
    assert_eq!(
        entries[6],
        MenuEntry::Check {
            id: MenuItemId::Like,
            label: "Like".into(),
            enabled: true,
            visible: true,
            checked: false,
        }
    );
    assert!(matches!(
        &entries[12],
        MenuEntry::Submenu {
            id: MenuItemId::Quality,
            items,
            ..
        } if items.len() == 4
            && matches!(
                items[3],
                MenuEntry::Radio {
                    id: MenuItemId::QualityUq,
                    enabled: false,
                    visible: false,
                    checked: false,
                    ..
                }
            )
    ));
}

#[test]
fn labels_translate_in_all_seven_languages() {
    let expected = [
        (
            Lang::En,
            "Show",
            "Play",
            "Pause",
            "Like",
            "Quit",
            "Quality",
            "Settings...",
        ),
        (
            Lang::Ru,
            "Открыть",
            "Слушать",
            "Пауза",
            "Лайкнуть",
            "Выход",
            "Качество",
            "Настройки...",
        ),
        (
            Lang::Tr,
            "Göster",
            "Çal",
            "Duraklat",
            "Beğen",
            "Çıkış",
            "Kalite",
            "Ayarlar...",
        ),
        (
            Lang::Ko,
            "열기",
            "재생",
            "일시정지",
            "좋아요",
            "종료",
            "음질",
            "설정...",
        ),
        (
            Lang::Pt,
            "Mostrar",
            "Reproduzir",
            "Pausar",
            "Curtir",
            "Sair",
            "Qualidade",
            "Configurações...",
        ),
        (
            Lang::Es,
            "Mostrar",
            "Reproducir",
            "Pausa",
            "Me gusta",
            "Salir",
            "Calidad",
            "Ajustes...",
        ),
        (
            Lang::Fr,
            "Afficher",
            "Lire",
            "Pause",
            "J'aime",
            "Quitter",
            "Qualité",
            "Paramètres...",
        ),
        (
            Lang::Uk,
            "Відкрити",
            "Слухати",
            "Пауза",
            "Лайкнути",
            "Вихід",
            "Якість",
            "Налаштування...",
        ),
        (
            Lang::De,
            "Anzeigen",
            "Abspielen",
            "Pause",
            "Liken",
            "Beenden",
            "Qualität",
            "Einstellungen...",
        ),
        (
            Lang::Ar,
            "إظهار",
            "تشغيل",
            "إيقاف مؤقت",
            "إعجاب",
            "إنهاء",
            "الجودة",
            "الإعدادات...",
        ),
        (
            Lang::Zh,
            "显示",
            "播放",
            "暂停",
            "喜欢",
            "退出",
            "音质",
            "设置...",
        ),
    ];
    for (lang, show, play, pause, like, quit, quality, settings) in expected {
        let labels = TrayLabels::for_lang(lang);
        assert_eq!(labels.show, show, "{lang}");
        assert_eq!(labels.play, play, "{lang}");
        assert_eq!(labels.pause, pause, "{lang}");
        assert_eq!(labels.like, like, "{lang}");
        assert_eq!(labels.quit, quit, "{lang}");
        assert_eq!(labels.quality, quality, "{lang}");
        assert_eq!(labels.settings, settings, "{lang}");
        assert!(!labels.mini.is_empty());
        assert!(!labels.nothing_playing.is_empty());
        assert!(!labels.offline.is_empty());
        assert!(!labels.downloads.is_empty());
        assert!(!labels.sync.is_empty());
        assert!(!labels.sleep.is_empty());
        assert!(!labels.room.is_empty());
    }
}

#[test]
fn idle_and_local_track_states_control_enabled_and_checked() {
    let idle = build_menu(&MenuState::default());
    assert!(idle.contains(&MenuEntry::Action {
        id: MenuItemId::PlayPause,
        label: "Play / Pause".into(),
        enabled: true,
        visible: true,
        icon: Some("media-playback-start"),
    }));
    assert!(idle.contains(&MenuEntry::Action {
        id: MenuItemId::Prev,
        label: "Previous".into(),
        enabled: false,
        visible: true,
        icon: Some("media-skip-backward"),
    }));
    assert!(idle.contains(&MenuEntry::Check {
        id: MenuItemId::Like,
        label: "Like".into(),
        enabled: false,
        visible: true,
        checked: false,
    }));

    let local = build_menu(&MenuState {
        playing: true,
        liked: true,
        can_like: false,
        ..base_state()
    });
    assert!(local.contains(&MenuEntry::Check {
        id: MenuItemId::Like,
        label: "Like".into(),
        enabled: false,
        visible: true,
        checked: false,
    }));
}
