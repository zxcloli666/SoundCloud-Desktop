use sc_app::{Builder, Change};
use sc_i18n::Lang;
use sc_library::Library;
use sc_player::Player;
use sc_settings::{Language, SettingsHandle};
use scd_autostart::AutostartHandle;
use scd_settings::{CloseAction, DesktopSettingsHandle};
use scd_tray::{ClosePreference, MenuState, TrayAction, TrayConfig, TrayHandle};
use tokio::sync::broadcast::error::RecvError;

use crate::actions::{self, MediaAction};

pub fn register(
    app: &mut Builder,
    config: TrayConfig,
    settings: SettingsHandle,
    desktop: DesktopSettingsHandle,
    autostart: AutostartHandle,
    player: Player,
    library: Library,
) -> TrayHandle {
    let initial_menu = menu_state_of(&settings, &player, &library);
    let initial_close = map_close_action(desktop.get().close_action);
    let config = config
        .with_initial_menu(initial_menu)
        .with_close_preference(initial_close)
        .on_availability(move |available| {
            autostart.set_tray_available(available);
        });

    let runtime = app.runtime().clone();
    let action_player = player.clone();
    let action_library = library.clone();
    let handle = scd_tray::register(app, config, move |action| {
        if let Some(media) = map_action(action) {
            actions::dispatch(media, &action_player, &action_library, &runtime);
        }
    });

    let mut last_menu = initial_menu;
    let mut last_close = initial_close;
    let mut bus = app.store().bus().subscribe();
    let follower = handle.clone();
    app.runtime().spawn(async move {
        loop {
            match bus.recv().await {
                Ok(Change::Slice(slice)) if is_relevant(&slice.key) => {}
                Ok(Change::Slice(_)) | Ok(Change::Event(_)) => continue,
                Err(RecvError::Closed) => return,
                Err(RecvError::Lagged(_)) => {}
            }
            let next_menu = menu_state_of(&settings, &player, &library);
            if next_menu != last_menu {
                follower.sync_menu(next_menu);
                last_menu = next_menu;
            }
            let next_close = map_close_action(desktop.get().close_action);
            if next_close != last_close {
                follower.set_close_preference(next_close);
                last_close = next_close;
            }
        }
    });

    handle
}

fn is_relevant(key: &str) -> bool {
    key == sc_settings::SLICE_KEY
        || key == scd_settings::SLICE_KEY
        || key == sc_player::NOW_KEY
        || key.starts_with(sc_library::REACTION_FAMILY)
}

fn menu_state_of(settings: &SettingsHandle, player: &Player, library: &Library) -> MenuState {
    let lang = map_lang(settings.get().language);
    let now = player.now();
    let has_track = now.track.is_some();
    let can_like = now
        .track
        .as_deref()
        .is_some_and(|urn| !urn.starts_with("local:"));
    let liked = now
        .track
        .as_deref()
        .filter(|_| can_like)
        .is_some_and(|urn| library.reaction(urn).liked);
    MenuState {
        lang,
        has_track,
        playing: now.playing,
        liked,
        can_like,
    }
}

fn map_action(action: TrayAction) -> Option<MediaAction> {
    match action {
        TrayAction::PlayPause => Some(MediaAction::PlayPause),
        TrayAction::Previous => Some(MediaAction::Prev),
        TrayAction::Next => Some(MediaAction::Next),
        TrayAction::Like => Some(MediaAction::Like),
        TrayAction::ShowWindow | TrayAction::ToggleMiniPlayer | TrayAction::Quit => None,
    }
}

fn map_close_action(action: CloseAction) -> ClosePreference {
    match action {
        CloseAction::Tray => ClosePreference::Tray,
        CloseAction::Quit => ClosePreference::Quit,
    }
}

fn map_lang(language: Language) -> Lang {
    match language {
        Language::En => Lang::En,
        Language::Ru => Lang::Ru,
        Language::Tr => Lang::Tr,
        Language::Ko => Lang::Ko,
        Language::Pt => Lang::Pt,
        Language::Es => Lang::Es,
        Language::Fr => Lang::Fr,
    }
}
