pub const CORE_SHELL_KEYS: &[&str] = &[
    "auth.session",
    "api.hosts",
    "settings.core",
    "settings.desktop",
    "themes.look",
    "themes.active",
    "themes.custom_css",
    "themes.font",
    "wallpaper.state",
    "window.state",
    "app_icon.state",
    "ui.route",
    "ui.scroll",
    "ui.home_layout",
    "ui.perf",
    "ui.shell",
    "ui.player_track",
    "ui.player_reactions",
    "ui.activity",
    "ui.toasts",
    "ui.scene_glow",
    "ui.scene_ambient",
    "ui.lyrics_panel",
    "ui.chat_dock",
    "ui.chat_badge",
    "player.now",
    "player.deck",
    "player.clock",
    "tray.status",
    "hotkeys.status",
    "rooms.state",
    "ui.voice_mic",
];

pub const TRAY_KEYS: &[&str] = &[
    "settings.core",
    "settings.desktop",
    "themes.look",
    "themes.active",
    "themes.custom_css",
    "themes.font",
    "ui.perf",
    "palette.current",
    "player.now",
    "player.deck",
    "player.clock",
    "player.queue",
    "ui.player_track",
    "ui.player_reactions",
    "ui.activity",
    "tray.status",
];

pub fn collect_keys(is_main: bool, route: &str) -> Vec<String> {
    if !is_main {
        return TRAY_KEYS.iter().map(|&k| k.to_owned()).collect();
    }
    let mut keys: Vec<String> = CORE_SHELL_KEYS.iter().map(|&k| k.to_owned()).collect();
    for key in route_slice_keys(route) {
        if !keys.iter().any(|existing| existing == key) {
            keys.push((*key).to_owned());
        }
    }
    keys
}

fn route_slice_keys(route: &str) -> &'static [&'static str] {
    let trimmed = route.trim_start_matches('/');
    let mut parts = trimmed.split('/');
    let head = parts.next().unwrap_or("");
    let second = parts.next().unwrap_or("");
    match head {
        "library" if !second.is_empty() => {
            &["ui.library_layout", "ui.library_collection", "ui.selection"]
        }
        "library" => &["ui.library_layout", "ui.library_hub"],
        "home" => &[
            "ui.home_wave",
            "ui.home_up_next",
            "ui.home_shelf",
            "ui.home_moments",
            "ui.home_releases",
            "ui.home_archive",
            "ui.scene_deck",
            "palette.current",
        ],
        "offline" => &[
            "ui.offline_head",
            "ui.offline_toolbar",
            "ui.offline_list",
            "ui.offline_collections",
            "ui.offline_storage",
            "ui.offline_forge",
            "cache.saved",
            "cache.offline",
            "local.library",
            "local.view",
        ],
        "settings" => &[
            "ui.settings_search",
            "ui.settings_storage",
            "ui.settings_actions",
            "autostart.state",
            "discord.status",
            "obs.status",
            "storage.location",
            "render_mode.state",
            "keychain.status",
            "updater.status",
        ],
        "search" => &[
            "ui.search_header",
            "ui.search_state",
            "ui.search_tracks",
            "ui.search_strips",
            "ui.search_collections",
        ],
        "discover" => &[
            "ui.discover_atlas",
            "ui.discover_territory",
            "ui.discover_featured",
            "ui.discover_stations",
            "ui.discover_catalog",
        ],
        "playlist" => &[
            "ui.playlist_hero",
            "ui.playlist_like",
            "ui.playlist_play",
            "ui.playlist_curator",
            "ui.playlist_ledger",
            "ui.playlist_ribbon",
            "ui.playlist_tracks",
            "ui.playlist_more",
            "ui.playlist_save",
        ],
        "album" => &[
            "ui.album_hero",
            "ui.album_like",
            "ui.album_play",
            "ui.album_cast",
            "ui.album_tracks",
            "ui.album_save",
        ],
        "track" => &[
            "ui.track_hero",
            "ui.track_play",
            "ui.track_like",
            "ui.track_waveform",
            "ui.track_liner",
            "ui.track_lyrics",
            "ui.track_similar",
            "ui.track_comments",
            "ui.track_sleeve",
        ],
        "artist" => &[
            "ui.artist_hero",
            "ui.artist_play",
            "ui.artist_wave",
            "ui.artist_tabs",
            "ui.artist_tracks",
            "ui.artist_covers",
            "ui.artist_albums",
            "ui.artist_related",
        ],
        "user" => &[
            "ui.user_hero",
            "ui.user_follow",
            "ui.user_play",
            "ui.user_my_music",
            "ui.user_tabs",
            "ui.user_tracks",
            "ui.user_playlists",
            "ui.user_connections",
        ],
        "chats" => &[
            "ui.chat_shell",
            "ui.chat_list",
            "ui.chat_relogin",
            "ui.chat_devices",
            "ui.chat_people",
            "chat.status",
            "chat.list",
        ],
        "moments" => &["ui.moments", "ui.scene_moments"],
        "recap" => &["ui.recap"],
        "star" => &[
            "pay.plans",
            "pay.subscription",
            "pay.chooser",
            "pay.shared",
            "pay.viewer_aura",
        ],
        _ => &[],
    }
}
