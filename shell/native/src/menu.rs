#[cfg(target_os = "macos")]
use muda::{Menu, PredefinedMenuItem, Submenu};

#[cfg(target_os = "macos")]
pub struct AppMenu {
    _menu: Menu,
}

#[cfg(target_os = "macos")]
pub fn install() -> Option<AppMenu> {
    let menu = Menu::new();
    let app_sub = Submenu::with_items(
        "SoundCloud Desktop",
        true,
        &[
            &PredefinedMenuItem::about(None, None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::services(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &PredefinedMenuItem::show_all(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::quit(None),
        ],
    )
    .ok()?;
    let edit_sub = Submenu::with_items(
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(None),
            &PredefinedMenuItem::redo(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::cut(None),
            &PredefinedMenuItem::copy(None),
            &PredefinedMenuItem::paste(None),
            &PredefinedMenuItem::select_all(None),
        ],
    )
    .ok()?;
    menu.append_items(&[&app_sub, &edit_sub]).ok()?;
    menu.init_for_nsapp();
    Some(AppMenu { _menu: menu })
}
