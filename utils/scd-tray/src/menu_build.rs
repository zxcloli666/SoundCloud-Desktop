use crate::labels::TrayLabels;
use crate::menu::{MenuEntry, MenuItemId, MenuQuality, MenuState, truncate_chars};

const MENU_TEXT_LIMIT: usize = 42;
const ROOM_TITLE_LIMIT: usize = 24;

pub fn build_menu(state: &MenuState) -> Vec<MenuEntry> {
    let labels = TrayLabels::for_lang(state.lang);
    let can_like = state.has_track && state.can_like;
    let status_enabled = state.update_version.is_some();
    let now_label = state
        .now_playing
        .as_deref()
        .map(|text| truncate_chars(text, MENU_TEXT_LIMIT))
        .unwrap_or_else(|| labels.nothing_playing.clone());
    let play_icon = if state.playing {
        "media-playback-pause"
    } else {
        "media-playback-start"
    };
    let download_label = state
        .download
        .map(|(done, total)| format!("{}: {done} / {total}", labels.downloads))
        .unwrap_or_default();
    let sync_visible = state.sync_error || state.sync_pending.is_some();
    let sync_label = if state.sync_error {
        labels.sync_error.clone()
    } else if let Some(pending) = state.sync_pending {
        format!("{}: {pending}", labels.sync)
    } else {
        String::new()
    };
    let sleep_visible = state.sleep_end_of_track || state.sleep_minutes.is_some();
    let sleep_label = if state.sleep_end_of_track {
        format!("{}: {}", labels.sleep, labels.sleep_track_end)
    } else if let Some(mins) = state.sleep_minutes {
        format!("{}: {mins} {}", labels.sleep, labels.minutes_short)
    } else {
        String::new()
    };
    let room_label = state
        .room
        .as_ref()
        .map(|(title, count)| {
            let short = truncate_chars(title, ROOM_TITLE_LIMIT);
            format!("{}: {short} ({count})", labels.room)
        })
        .unwrap_or_default();
    let quality = effective_quality(state);

    vec![
        MenuEntry::Action {
            id: MenuItemId::Status,
            label: status_header_label(state, &labels),
            enabled: status_enabled,
            visible: true,
            icon: status_enabled.then_some("software-update-available"),
        },
        MenuEntry::Action {
            id: MenuItemId::NowPlaying,
            label: now_label,
            enabled: false,
            visible: true,
            icon: None,
        },
        MenuEntry::Separator,
        MenuEntry::Action {
            id: MenuItemId::PlayPause,
            label: labels
                .play_pause_for(state.has_track, state.playing)
                .to_owned(),
            enabled: true,
            visible: true,
            icon: Some(play_icon),
        },
        MenuEntry::Action {
            id: MenuItemId::Prev,
            label: labels.prev.clone(),
            enabled: state.has_track,
            visible: true,
            icon: Some("media-skip-backward"),
        },
        MenuEntry::Action {
            id: MenuItemId::Next,
            label: labels.next.clone(),
            enabled: state.has_track,
            visible: true,
            icon: Some("media-skip-forward"),
        },
        MenuEntry::Check {
            id: MenuItemId::Like,
            label: labels.like.clone(),
            enabled: can_like,
            visible: true,
            checked: can_like && state.liked,
        },
        MenuEntry::Action {
            id: MenuItemId::Download,
            label: download_label,
            enabled: state.download.is_some(),
            visible: state.download.is_some(),
            icon: Some("folder-download"),
        },
        MenuEntry::Action {
            id: MenuItemId::Sync,
            label: sync_label,
            enabled: sync_visible,
            visible: sync_visible,
            icon: Some("emblem-synchronizing"),
        },
        MenuEntry::Action {
            id: MenuItemId::Sleep,
            label: sleep_label,
            enabled: sleep_visible,
            visible: sleep_visible,
            icon: Some("weather-clear-night"),
        },
        MenuEntry::Action {
            id: MenuItemId::Room,
            label: room_label,
            enabled: state.room.is_some(),
            visible: state.room.is_some(),
            icon: Some("audio-headphones"),
        },
        MenuEntry::Separator,
        MenuEntry::Submenu {
            id: MenuItemId::Quality,
            label: labels.quality.clone(),
            enabled: true,
            visible: true,
            items: quality_items(quality, state.uq_allowed, &labels),
        },
        MenuEntry::Separator,
        MenuEntry::Action {
            id: MenuItemId::Show,
            label: labels.show.clone(),
            enabled: true,
            visible: true,
            icon: None,
        },
        MenuEntry::Action {
            id: MenuItemId::Mini,
            label: labels.mini.clone(),
            enabled: !state.disable_mini_player,
            visible: !state.disable_mini_player,
            icon: None,
        },
        MenuEntry::Action {
            id: MenuItemId::Settings,
            label: labels.settings.clone(),
            enabled: true,
            visible: true,
            icon: Some("preferences-system"),
        },
        MenuEntry::Separator,
        MenuEntry::Action {
            id: MenuItemId::Quit,
            label: labels.quit.clone(),
            enabled: true,
            visible: true,
            icon: Some("application-exit"),
        },
    ]
}

pub(crate) fn effective_quality(state: &MenuState) -> MenuQuality {
    if state.quality == MenuQuality::Uq && !state.uq_allowed {
        MenuQuality::Hq
    } else {
        state.quality
    }
}

fn quality_items(selected: MenuQuality, uq_allowed: bool, labels: &TrayLabels) -> Vec<MenuEntry> {
    vec![
        MenuEntry::Radio {
            id: MenuItemId::QualityAuto,
            label: labels.quality_auto.clone(),
            enabled: true,
            visible: true,
            checked: selected == MenuQuality::Auto,
        },
        MenuEntry::Radio {
            id: MenuItemId::QualitySq,
            label: "SQ".to_owned(),
            enabled: true,
            visible: true,
            checked: selected == MenuQuality::Sq,
        },
        MenuEntry::Radio {
            id: MenuItemId::QualityHq,
            label: "HQ".to_owned(),
            enabled: true,
            visible: true,
            checked: selected == MenuQuality::Hq,
        },
        MenuEntry::Radio {
            id: MenuItemId::QualityUq,
            label: "UQ".to_owned(),
            enabled: uq_allowed,
            visible: uq_allowed,
            checked: selected == MenuQuality::Uq,
        },
    ]
}

fn status_header_label(state: &MenuState, labels: &TrayLabels) -> String {
    if let Some(version) = state.update_version.as_deref() {
        return format!("{} {version}", labels.update);
    }
    let mut base = if state.version.is_empty() {
        "SoundCloud".to_owned()
    } else {
        format!("SoundCloud v{}", state.version)
    };
    if state.offline {
        base.push_str(" · ");
        base.push_str(&labels.offline);
    } else if let Some(days) = state.star_days {
        base.push_str(&format!(" · STAR ({days} {})", labels.days_short));
    }
    base
}
