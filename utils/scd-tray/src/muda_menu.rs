use muda::{CheckMenuItem, Menu, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, Rect};

use crate::action::TrayRect;
use crate::icon::TrayIconImage;
use crate::menu::{MenuChange, MenuEntry, MenuItemId, MenuState, build_menu};

pub(crate) struct NativeMenuItems {
    show: MenuItem,
    mini: MenuItem,
    play_pause: MenuItem,
    prev: MenuItem,
    next: MenuItem,
    like: CheckMenuItem,
    quit: MenuItem,
}

impl NativeMenuItems {
    pub(crate) fn build(state: &MenuState) -> Result<(Menu, Self), String> {
        let entries = build_menu(state);
        let mut show = None;
        let mut mini = None;
        let mut play_pause = None;
        let mut prev = None;
        let mut next = None;
        let mut like = None;
        let mut quit = None;

        let menu = Menu::new();
        for entry in entries {
            match entry {
                MenuEntry::Action { id, label, enabled } => {
                    let item = MenuItem::with_id(MenuId::new(id.as_str()), label, enabled, None);
                    menu.append(&item).map_err(|error| error.to_string())?;
                    match id {
                        MenuItemId::Show => show = Some(item),
                        MenuItemId::Mini => mini = Some(item),
                        MenuItemId::PlayPause => play_pause = Some(item),
                        MenuItemId::Prev => prev = Some(item),
                        MenuItemId::Next => next = Some(item),
                        MenuItemId::Quit => quit = Some(item),
                        MenuItemId::Like => {}
                    }
                }
                MenuEntry::Check {
                    id,
                    label,
                    enabled,
                    checked,
                } => {
                    let item = CheckMenuItem::with_id(
                        MenuId::new(id.as_str()),
                        label,
                        enabled,
                        checked,
                        None,
                    );
                    menu.append(&item).map_err(|error| error.to_string())?;
                    if id == MenuItemId::Like {
                        like = Some(item);
                    }
                }
                MenuEntry::Separator => {
                    menu.append(&PredefinedMenuItem::separator())
                        .map_err(|error| error.to_string())?;
                }
            }
        }

        Ok((
            menu,
            Self {
                show: show.ok_or("missing show item")?,
                mini: mini.ok_or("missing mini item")?,
                play_pause: play_pause.ok_or("missing play_pause item")?,
                prev: prev.ok_or("missing prev item")?,
                next: next.ok_or("missing next item")?,
                like: like.ok_or("missing like item")?,
                quit: quit.ok_or("missing quit item")?,
            },
        ))
    }

    pub(crate) fn apply(&self, changes: &[MenuChange]) {
        for change in changes {
            match change {
                MenuChange::SetText { id, text } => match id {
                    MenuItemId::Show => self.show.set_text(text),
                    MenuItemId::Mini => self.mini.set_text(text),
                    MenuItemId::PlayPause => self.play_pause.set_text(text),
                    MenuItemId::Prev => self.prev.set_text(text),
                    MenuItemId::Next => self.next.set_text(text),
                    MenuItemId::Like => self.like.set_text(text),
                    MenuItemId::Quit => self.quit.set_text(text),
                },
                MenuChange::SetEnabled { id, enabled } => match id {
                    MenuItemId::Show => self.show.set_enabled(*enabled),
                    MenuItemId::Mini => self.mini.set_enabled(*enabled),
                    MenuItemId::PlayPause => self.play_pause.set_enabled(*enabled),
                    MenuItemId::Prev => self.prev.set_enabled(*enabled),
                    MenuItemId::Next => self.next.set_enabled(*enabled),
                    MenuItemId::Like => self.like.set_enabled(*enabled),
                    MenuItemId::Quit => self.quit.set_enabled(*enabled),
                },
                MenuChange::SetChecked { id, checked } => {
                    if *id == MenuItemId::Like {
                        self.like.set_checked(*checked);
                    }
                }
            }
        }
    }
}

pub(crate) fn to_tray_icon(image: &TrayIconImage) -> Result<Icon, String> {
    Icon::from_rgba(image.rgba.clone(), image.width, image.height)
        .map_err(|error| error.to_string())
}

pub(crate) fn to_tray_rect(rect: Rect) -> Option<TrayRect> {
    if rect.size.width == 0 && rect.size.height == 0 {
        return None;
    }
    Some(TrayRect {
        x: rect.position.x,
        y: rect.position.y,
        width: rect.size.width,
        height: rect.size.height,
    })
}
