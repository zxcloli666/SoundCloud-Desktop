use sc_app::Store;
use scd_settings::{
    DesktopSettings, LayoutScope, default_zone, is_default_scope, resolve_scope, stays_last,
    zone_ids,
};

use super::themes::read_chat_nav_visible;
use super::types::{LayoutItemView, LayoutsView, SurfaceItemView, SurfaceLayoutView};

fn resolve_list(
    scope: LayoutScope,
    settings: &DesktopSettings,
    chat_shown: bool,
) -> (Vec<LayoutItemView>, bool) {
    let saved = settings.layouts.scope(scope);
    let entries = resolve_scope(scope, saved, chat_shown)
        .into_iter()
        .map(|entry| {
            let locked = scope.is_locked(&entry.id);
            let fixed = locked || stays_last(&entry.id);
            LayoutItemView {
                id: entry.id,
                hidden: entry.hidden,
                locked,
                fixed,
            }
        })
        .collect();
    let is_default = is_default_scope(scope, saved, chat_shown);
    (entries, is_default)
}

fn resolve_surface(scope: LayoutScope, settings: &DesktopSettings) -> SurfaceLayoutView {
    let saved = settings.layouts.scope(scope);
    let resolved = resolve_scope(scope, saved, true);
    let zones = zone_ids(scope, &resolved, false);
    let all_zones = zone_ids(scope, &resolved, true);
    let entries = resolved
        .into_iter()
        .map(|entry| SurfaceItemView {
            zone: entry.zone.unwrap_or_else(|| default_zone(scope, &entry.id)),
            id: entry.id,
            hidden: entry.hidden,
        })
        .collect();
    let is_default = is_default_scope(scope, saved, true);
    SurfaceLayoutView {
        entries,
        zones,
        all_zones,
        is_default,
    }
}

pub(crate) fn build_layouts_view(store: &Store) -> LayoutsView {
    let settings: DesktopSettings = store
        .get(scd_settings::SLICE_KEY)
        .and_then(|s| serde_json::from_value((*s.value).clone()).ok())
        .unwrap_or_default();
    let chat_shown = read_chat_nav_visible(store);
    let (sidebar, sidebar_ok) = resolve_list(LayoutScope::Sidebar, &settings, chat_shown);
    let (quick, quick_ok) = resolve_list(LayoutScope::Quick, &settings, chat_shown);
    let (library, library_default) = resolve_list(LayoutScope::Library, &settings, chat_shown);
    let (home, home_ok) = resolve_list(LayoutScope::Home, &settings, chat_shown);
    let (stations, stations_ok) = resolve_list(LayoutScope::Stations, &settings, chat_shown);
    let player = resolve_surface(LayoutScope::Player, &settings);
    let deck = resolve_surface(LayoutScope::Deck, &settings);
    LayoutsView {
        sidebar,
        quick,
        library,
        home,
        stations,
        player_default: player.is_default,
        deck_default: deck.is_default,
        player,
        deck,
        sidebar_default: sidebar_ok && quick_ok,
        library_default,
        home_default: home_ok && stations_ok,
        pinned_playlists: settings.pinned_playlists,
        pinned_artists: settings.pinned_artists,
    }
}

pub(crate) fn is_layout_key(key: &str) -> bool {
    key == scd_settings::SLICE_KEY || key == crate::ui_chat::UI_CHAT_SHELL_KEY
}
