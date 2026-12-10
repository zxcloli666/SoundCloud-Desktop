use sc_i18n::Lang;
use scd_tray::{
    MenuChange, MenuItemId, MenuQuality, MenuState, build_menu, diff_menu, truncate_tooltip,
};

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
fn diff_updates_items_in_place_and_is_empty_when_unchanged() {
    let paused = base_state();
    let playing = MenuState {
        playing: true,
        ..paused.clone()
    };
    assert_eq!(
        diff_menu(&paused, &playing),
        vec![
            MenuChange::SetText {
                id: MenuItemId::PlayPause,
                text: "Pause".into(),
            },
            MenuChange::SetIcon {
                id: MenuItemId::PlayPause,
                icon: Some("media-playback-pause"),
            },
        ]
    );

    let liked = MenuState {
        liked: true,
        ..playing.clone()
    };
    assert_eq!(
        diff_menu(&playing, &liked),
        vec![MenuChange::SetChecked {
            id: MenuItemId::Like,
            checked: true,
        }]
    );

    assert!(diff_menu(&liked, &liked).is_empty());

    let with_activity = MenuState {
        download: Some((14, 32)),
        sync_pending: Some(3),
        sleep_minutes: Some(15),
        room: Some(("Chill".into(), 4)),
        ..liked.clone()
    };
    assert_eq!(build_menu(&liked).len(), build_menu(&with_activity).len());
    let changes = diff_menu(&liked, &with_activity);
    assert!(changes.contains(&MenuChange::SetVisible {
        id: MenuItemId::Download,
        visible: true,
    }));
    assert!(changes.contains(&MenuChange::SetText {
        id: MenuItemId::Download,
        text: "Downloads: 14 / 32".into(),
    }));
    assert!(changes.contains(&MenuChange::SetVisible {
        id: MenuItemId::Sync,
        visible: true,
    }));
    assert!(changes.contains(&MenuChange::SetVisible {
        id: MenuItemId::Sleep,
        visible: true,
    }));
    assert!(changes.contains(&MenuChange::SetVisible {
        id: MenuItemId::Room,
        visible: true,
    }));
}

#[test]
fn quality_submenu_shows_uq_only_when_allowed_and_diffs_in_place() {
    let no_uq = base_state();
    let with_uq = MenuState {
        uq_allowed: true,
        quality: MenuQuality::Uq,
        ..no_uq.clone()
    };
    let changes = diff_menu(&no_uq, &with_uq);
    assert!(changes.contains(&MenuChange::SetChecked {
        id: MenuItemId::QualityAuto,
        checked: false,
    }));
    assert!(changes.contains(&MenuChange::SetEnabled {
        id: MenuItemId::QualityUq,
        enabled: true,
    }));
    assert!(changes.contains(&MenuChange::SetVisible {
        id: MenuItemId::QualityUq,
        visible: true,
    }));
    assert!(changes.contains(&MenuChange::SetChecked {
        id: MenuItemId::QualityUq,
        checked: true,
    }));
}

#[test]
fn tooltip_truncates_within_utf16_limit() {
    let long = "🎵".repeat(80);
    let truncated = truncate_tooltip(&long);
    assert!(truncated.encode_utf16().count() <= 120);
    assert!(truncated.ends_with('…'));
}
