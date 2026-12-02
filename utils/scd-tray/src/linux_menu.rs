use std::io::Read;
use std::path::Path;
use std::sync::OnceLock;

use ksni::menu::{CheckmarkItem, MenuItem, RadioGroup, RadioItem, StandardItem, SubMenu};

use crate::driver::RawTrayEvent;
use crate::icon::TrayIconImage;
use crate::linux::ScdKsniTray;
use crate::menu::{MenuEntry, MenuItemId, MenuQuality, MenuState, build_menu};
use crate::menu_build::effective_quality;

static IS_SANDBOXED: OnceLock<bool> = OnceLock::new();

pub(crate) fn to_ksni_icon(image: &TrayIconImage) -> ksni::Icon {
    let mut data = image.rgba.clone();
    for pixel in data.as_chunks_mut::<4>().0 {
        pixel.rotate_right(1);
    }
    ksni::Icon {
        width: image.width as i32,
        height: image.height as i32,
        data,
    }
}

pub(crate) fn is_sandboxed() -> bool {
    *IS_SANDBOXED.get_or_init(|| Path::new("/.flatpak-info").exists() || is_snap())
}

fn is_snap() -> bool {
    let path = format!("/proc/{}/cgroup", std::process::id());
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut buffer = String::new();
    if file.read_to_string(&mut buffer).is_err() {
        return false;
    }
    buffer.lines().any(|line| {
        let Some((n, rest)) = line.split_once(':') else {
            return false;
        };
        if n.parse::<u32>().is_err() {
            return false;
        }
        let Some((ctrl, unit)) = rest.split_once(':') else {
            return false;
        };
        if !matches!(ctrl, "" | "freezer" | "name=systemd") {
            return false;
        }
        Path::new(unit)
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("snap."))
    })
}

pub(crate) fn build_ksni_menu(state: &MenuState) -> Vec<MenuItem<ScdKsniTray>> {
    let entries = build_menu(state);
    let selected_quality = effective_quality(state).index();
    let mut out = Vec::with_capacity(entries.len());
    for entry in entries {
        match entry {
            MenuEntry::Action {
                id,
                label,
                enabled,
                visible,
                icon,
            } => {
                out.push(
                    StandardItem {
                        label: escape_mnemonic(&label),
                        enabled,
                        visible,
                        icon_name: icon.unwrap_or_default().to_owned(),
                        activate: Box::new(move |tray: &mut ScdKsniTray| {
                            tray.emit(RawTrayEvent::Menu(id));
                        }),
                        ..Default::default()
                    }
                    .into(),
                );
            }
            MenuEntry::Check {
                id,
                label,
                enabled,
                visible,
                checked,
            } => {
                out.push(
                    CheckmarkItem {
                        label: escape_mnemonic(&label),
                        enabled,
                        visible,
                        checked,
                        activate: Box::new(move |tray: &mut ScdKsniTray| {
                            tray.emit(RawTrayEvent::Menu(id));
                        }),
                        ..Default::default()
                    }
                    .into(),
                );
            }
            MenuEntry::Submenu {
                label,
                enabled,
                visible,
                items,
                ..
            } => {
                let options: Vec<RadioItem> = items
                    .into_iter()
                    .filter_map(|child| match child {
                        MenuEntry::Radio {
                            label,
                            enabled,
                            visible,
                            ..
                        } => Some(RadioItem {
                            label: escape_mnemonic(&label),
                            enabled,
                            visible,
                            ..Default::default()
                        }),
                        _ => None,
                    })
                    .collect();
                out.push(
                    SubMenu {
                        label: escape_mnemonic(&label),
                        enabled,
                        visible,
                        submenu: vec![
                            RadioGroup {
                                selected: selected_quality,
                                select: Box::new(|tray: &mut ScdKsniTray, idx: usize| {
                                    if let Some(quality) = MenuQuality::from_index(idx) {
                                        let id = match quality {
                                            MenuQuality::Auto => MenuItemId::QualityAuto,
                                            MenuQuality::Sq => MenuItemId::QualitySq,
                                            MenuQuality::Hq => MenuItemId::QualityHq,
                                            MenuQuality::Uq => MenuItemId::QualityUq,
                                        };
                                        tray.emit(RawTrayEvent::Menu(id));
                                    }
                                }),
                                options,
                            }
                            .into(),
                        ],
                        ..Default::default()
                    }
                    .into(),
                );
            }
            MenuEntry::Radio { .. } => {}
            MenuEntry::Separator => out.push(MenuItem::Separator),
        }
    }
    out
}

fn escape_mnemonic(text: &str) -> String {
    text.replace('_', "__")
}
