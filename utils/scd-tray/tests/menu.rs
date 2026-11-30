use sc_i18n::Lang;
use scd_tray::{MenuChange, MenuEntry, MenuItemId, MenuState, TrayLabels, build_menu, diff_menu};

#[test]
fn menu_structure_matches_expected_order_and_separators() {
    let entries = build_menu(&MenuState {
        lang: Lang::En,
        has_track: true,
        playing: false,
        liked: false,
        can_like: true,
    });
    assert_eq!(
        entries,
        vec![
            MenuEntry::Action {
                id: MenuItemId::Show,
                label: "Show".into(),
                enabled: true,
            },
            MenuEntry::Action {
                id: MenuItemId::Mini,
                label: "Mini player".into(),
                enabled: true,
            },
            MenuEntry::Separator,
            MenuEntry::Action {
                id: MenuItemId::PlayPause,
                label: "Play".into(),
                enabled: true,
            },
            MenuEntry::Action {
                id: MenuItemId::Prev,
                label: "Previous".into(),
                enabled: true,
            },
            MenuEntry::Action {
                id: MenuItemId::Next,
                label: "Next".into(),
                enabled: true,
            },
            MenuEntry::Check {
                id: MenuItemId::Like,
                label: "Like".into(),
                enabled: true,
                checked: false,
            },
            MenuEntry::Separator,
            MenuEntry::Action {
                id: MenuItemId::Quit,
                label: "Quit".into(),
                enabled: true,
            },
        ]
    );
}

#[test]
fn labels_translate_in_all_seven_languages() {
    let expected = [
        (Lang::En, "Show", "Play", "Pause", "Like", "Quit"),
        (Lang::Ru, "Открыть", "Слушать", "Пауза", "Лайкнуть", "Выход"),
        (Lang::Tr, "Göster", "Çal", "Duraklat", "Beğen", "Çıkış"),
        (Lang::Ko, "열기", "재생", "일시정지", "좋아요", "종료"),
        (
            Lang::Pt,
            "Mostrar",
            "Reproduzir",
            "Pausar",
            "Curtir",
            "Sair",
        ),
        (
            Lang::Es,
            "Mostrar",
            "Reproducir",
            "Pausa",
            "Me gusta",
            "Salir",
        ),
        (Lang::Fr, "Afficher", "Lire", "Pause", "J'aime", "Quitter"),
    ];
    for (lang, show, play, pause, like, quit) in expected {
        let labels = TrayLabels::for_lang(lang);
        assert_eq!(labels.show, show, "{lang}");
        assert_eq!(labels.play, play, "{lang}");
        assert_eq!(labels.pause, pause, "{lang}");
        assert_eq!(labels.like, like, "{lang}");
        assert_eq!(labels.quit, quit, "{lang}");
        assert!(!labels.mini.is_empty());
        assert!(!labels.play_pause.is_empty());
        assert!(!labels.prev.is_empty());
        assert!(!labels.next.is_empty());
    }
}

#[test]
fn idle_and_local_track_states_control_enabled_and_checked() {
    let idle = build_menu(&MenuState::default());
    assert!(idle.contains(&MenuEntry::Action {
        id: MenuItemId::PlayPause,
        label: "Play / Pause".into(),
        enabled: true,
    }));
    assert!(idle.contains(&MenuEntry::Action {
        id: MenuItemId::Prev,
        label: "Previous".into(),
        enabled: false,
    }));
    assert!(idle.contains(&MenuEntry::Check {
        id: MenuItemId::Like,
        label: "Like".into(),
        enabled: false,
        checked: false,
    }));

    let local = build_menu(&MenuState {
        lang: Lang::En,
        has_track: true,
        playing: true,
        liked: true,
        can_like: false,
    });
    assert!(local.contains(&MenuEntry::Check {
        id: MenuItemId::Like,
        label: "Like".into(),
        enabled: false,
        checked: false,
    }));
}

#[test]
fn diff_touches_only_the_changed_item() {
    let paused = MenuState {
        lang: Lang::En,
        has_track: true,
        playing: false,
        liked: false,
        can_like: true,
    };
    let playing = MenuState {
        playing: true,
        ..paused
    };
    assert_eq!(
        diff_menu(&paused, &playing),
        vec![MenuChange::SetText {
            id: MenuItemId::PlayPause,
            text: "Pause".into(),
        }]
    );

    let liked = MenuState {
        liked: true,
        ..playing
    };
    assert_eq!(
        diff_menu(&playing, &liked),
        vec![MenuChange::SetChecked {
            id: MenuItemId::Like,
            checked: true,
        }]
    );

    assert!(diff_menu(&liked, &liked).is_empty());
}
