use sc_i18n::Lang;

use crate::action::TrayAction;
use crate::labels::TrayLabels;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuItemId {
    Show,
    Mini,
    PlayPause,
    Prev,
    Next,
    Like,
    Quit,
}

impl MenuItemId {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Show => "show",
            Self::Mini => "mini",
            Self::PlayPause => "play_pause",
            Self::Prev => "prev",
            Self::Next => "next",
            Self::Like => "like",
            Self::Quit => "quit",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw {
            "show" => Some(Self::Show),
            "mini" => Some(Self::Mini),
            "play_pause" => Some(Self::PlayPause),
            "prev" => Some(Self::Prev),
            "next" => Some(Self::Next),
            "like" => Some(Self::Like),
            "quit" => Some(Self::Quit),
            _ => None,
        }
    }

    pub fn action(self) -> TrayAction {
        match self {
            Self::Show => TrayAction::ShowWindow,
            Self::Mini => TrayAction::ToggleMiniPlayer,
            Self::PlayPause => TrayAction::PlayPause,
            Self::Prev => TrayAction::Previous,
            Self::Next => TrayAction::Next,
            Self::Like => TrayAction::Like,
            Self::Quit => TrayAction::Quit,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MenuState {
    pub lang: Lang,
    pub has_track: bool,
    pub playing: bool,
    pub liked: bool,
    pub can_like: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuEntry {
    Action {
        id: MenuItemId,
        label: String,
        enabled: bool,
    },
    Check {
        id: MenuItemId,
        label: String,
        enabled: bool,
        checked: bool,
    },
    Separator,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuChange {
    SetText { id: MenuItemId, text: String },
    SetEnabled { id: MenuItemId, enabled: bool },
    SetChecked { id: MenuItemId, checked: bool },
}

pub fn build_menu(state: &MenuState) -> Vec<MenuEntry> {
    let labels = TrayLabels::for_lang(state.lang);
    let can_like = state.has_track && state.can_like;
    vec![
        MenuEntry::Action {
            id: MenuItemId::Show,
            label: labels.show.clone(),
            enabled: true,
        },
        MenuEntry::Action {
            id: MenuItemId::Mini,
            label: labels.mini.clone(),
            enabled: true,
        },
        MenuEntry::Separator,
        MenuEntry::Action {
            id: MenuItemId::PlayPause,
            label: labels
                .play_pause_for(state.has_track, state.playing)
                .to_owned(),
            enabled: true,
        },
        MenuEntry::Action {
            id: MenuItemId::Prev,
            label: labels.prev.clone(),
            enabled: state.has_track,
        },
        MenuEntry::Action {
            id: MenuItemId::Next,
            label: labels.next.clone(),
            enabled: state.has_track,
        },
        MenuEntry::Check {
            id: MenuItemId::Like,
            label: labels.like.clone(),
            enabled: can_like,
            checked: can_like && state.liked,
        },
        MenuEntry::Separator,
        MenuEntry::Action {
            id: MenuItemId::Quit,
            label: labels.quit.clone(),
            enabled: true,
        },
    ]
}

pub fn diff_menu(prev: &MenuState, next: &MenuState) -> Vec<MenuChange> {
    if prev == next {
        return Vec::new();
    }
    let old = build_menu(prev);
    let current = build_menu(next);
    let mut changes = Vec::new();
    for (before, after) in old.iter().zip(current.iter()) {
        match (before, after) {
            (
                MenuEntry::Action {
                    label: old_label,
                    enabled: old_enabled,
                    ..
                },
                MenuEntry::Action {
                    id,
                    label: new_label,
                    enabled: new_enabled,
                },
            ) => {
                if old_label != new_label {
                    changes.push(MenuChange::SetText {
                        id: *id,
                        text: new_label.clone(),
                    });
                }
                if old_enabled != new_enabled {
                    changes.push(MenuChange::SetEnabled {
                        id: *id,
                        enabled: *new_enabled,
                    });
                }
            }
            (
                MenuEntry::Check {
                    label: old_label,
                    enabled: old_enabled,
                    checked: old_checked,
                    ..
                },
                MenuEntry::Check {
                    id,
                    label: new_label,
                    enabled: new_enabled,
                    checked: new_checked,
                },
            ) => {
                if old_label != new_label {
                    changes.push(MenuChange::SetText {
                        id: *id,
                        text: new_label.clone(),
                    });
                }
                if old_enabled != new_enabled {
                    changes.push(MenuChange::SetEnabled {
                        id: *id,
                        enabled: *new_enabled,
                    });
                }
                if old_checked != new_checked {
                    changes.push(MenuChange::SetChecked {
                        id: *id,
                        checked: *new_checked,
                    });
                }
            }
            _ => {}
        }
    }
    changes
}
