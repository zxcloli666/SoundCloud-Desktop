use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::columns::TrackColumns;
use crate::enums::{
    CloseAction, DiscordRpcMode, DiscordRpcStatus, HomeAside, HomeShelfTab, InterfaceFont,
    LyricsVisualizerStyle, MiniPlayerGameLook, MiniPlayerMode, ObsTheme, PerfMode, PlayerSeekStyle,
    Scheme, StartupPage, ThemePreset, TrayLeftClick, WallpaperRotationOrder,
};
use crate::folders::PlaylistFolder;
use crate::hotkeys::GlobalHotkeys;
use crate::layouts::Layouts;
use crate::pins::{PinnedArtist, PinnedPlaylist};

pub const DEFAULT_ACCENT: &str = "#ff5500";
pub const DEFAULT_BG: &str = "#08080a";
pub const DEFAULT_OBS_PORT: u16 = 48555;
pub const DEFAULT_ROTATION_MINUTES: u16 = 15;
pub const DEFAULT_UI_SCALE: u16 = 100;
pub const DEFAULT_BACKGROUND_OPACITY: f64 = 0.15;
pub const DEFAULT_BACKGROUND_DIM: f64 = 0.0;
pub const DEFAULT_BACKGROUND_BLUR: u8 = 0;
pub const DEFAULT_DECK_COVER_OPACITY: f64 = 1.0;
pub const OBS_TEMPLATE: &str = "{artist} - {title}";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", default)]
pub struct DesktopSettings {
    pub scheme: Scheme,
    #[serde(alias = "accentColor")]
    pub accent_color: String,
    #[serde(alias = "bgPrimary")]
    pub bg_primary: String,
    #[serde(alias = "themePreset")]
    pub theme_preset: ThemePreset,
    #[serde(alias = "coverTint")]
    pub cover_tint: bool,
    #[serde(alias = "coverAccent")]
    pub cover_accent: bool,
    #[serde(alias = "liveBackground")]
    pub live_background: bool,
    #[serde(alias = "customCss")]
    pub custom_css: String,
    #[serde(alias = "customCssEnabled")]
    pub custom_css_enabled: bool,
    #[serde(alias = "perfMode")]
    pub perf_mode: PerfMode,
    #[serde(alias = "perfModeUserSet")]
    pub perf_mode_user_set: bool,
    #[serde(alias = "perfProbed")]
    pub perf_probed: bool,
    #[serde(alias = "backgroundImage")]
    pub background_image: String,
    #[serde(alias = "backgroundOpacity")]
    pub background_opacity: f64,
    #[serde(alias = "backgroundDim")]
    pub background_dim: f64,
    #[serde(alias = "backgroundBlur")]
    pub background_blur: u8,
    #[serde(alias = "wallpaperRotation")]
    pub wallpaper_rotation: bool,
    #[serde(alias = "wallpaperRotationNames")]
    pub wallpaper_rotation_names: Vec<String>,
    #[serde(alias = "wallpaperRotationMinutes")]
    pub wallpaper_rotation_minutes: u16,
    #[serde(alias = "wallpaperRotationOrder")]
    pub wallpaper_rotation_order: WallpaperRotationOrder,
    #[serde(alias = "wallhavenApiKeySet")]
    pub wallhaven_api_key_set: bool,
    #[serde(alias = "sidebarCollapsed")]
    pub sidebar_collapsed: bool,
    #[serde(alias = "startupPage")]
    pub startup_page: StartupPage,
    #[serde(alias = "closeAction")]
    pub close_action: CloseAction,
    pub keep_webview: bool,
    #[serde(alias = "uiScale")]
    pub ui_scale: u16,
    #[serde(alias = "miniPlayerOpacity")]
    pub mini_player_opacity: Option<f64>,
    #[serde(alias = "miniPlayerSolid")]
    pub mini_player_solid: bool,
    #[serde(alias = "miniPlayerMode")]
    pub mini_player_mode: MiniPlayerMode,
    #[serde(alias = "miniPlayerGameLook")]
    pub mini_player_game_look: MiniPlayerGameLook,
    #[serde(alias = "miniPlayerGameAnimations")]
    pub mini_player_game_animations: bool,
    #[serde(alias = "trackColumns")]
    pub track_columns: TrackColumns,
    #[serde(alias = "pinnedPlaylists")]
    pub pinned_playlists: Vec<PinnedPlaylist>,
    #[serde(alias = "pinnedArtists")]
    pub pinned_artists: Vec<PinnedArtist>,
    #[serde(alias = "interfaceFont")]
    pub interface_font: InterfaceFont,
    #[serde(alias = "customFontName")]
    pub custom_font_name: String,
    #[serde(alias = "customFontFile")]
    pub custom_font_file: String,
    pub layouts: Layouts,
    #[serde(alias = "playerSeekStyle")]
    pub player_seek_style: PlayerSeekStyle,
    #[serde(alias = "deckCoverOpacity")]
    pub deck_cover_opacity: f64,
    #[serde(alias = "homeShelfTab")]
    pub home_shelf_tab: HomeShelfTab,
    #[serde(alias = "homeShelfOpen")]
    pub home_shelf_open: bool,
    #[serde(alias = "homeAside")]
    pub home_aside: HomeAside,
    #[serde(alias = "artistWaveCollapsed")]
    pub artist_wave_collapsed: bool,
    #[serde(alias = "shareListeningActivity")]
    pub share_listening_activity: bool,
    #[serde(alias = "globalHotkeysEnabled")]
    pub global_hotkeys_enabled: bool,
    #[serde(alias = "globalHotkeys")]
    pub global_hotkeys: GlobalHotkeys,
    #[serde(alias = "discordRpcEnabled")]
    pub discord_rpc_enabled: bool,
    #[serde(alias = "discordRpcMode")]
    pub discord_rpc_mode: DiscordRpcMode,
    #[serde(alias = "discordRpcStatus")]
    pub discord_rpc_status: DiscordRpcStatus,
    #[serde(alias = "discordRpcShowButton")]
    pub discord_rpc_show_button: bool,
    #[serde(alias = "discordRpcHidePaused")]
    pub discord_rpc_hide_paused: bool,
    #[serde(alias = "discordRpcLyrics")]
    pub discord_rpc_lyrics: bool,
    #[serde(alias = "lyricsLocalAutosync")]
    pub lyrics_local_autosync: bool,
    #[serde(alias = "autoDownloadLikes")]
    pub auto_download_likes: bool,
    #[serde(alias = "obsEnabled")]
    pub obs_enabled: bool,
    #[serde(alias = "obsServer")]
    pub obs_server: bool,
    #[serde(alias = "obsPort")]
    pub obs_port: u16,
    #[serde(alias = "obsTheme")]
    pub obs_theme: ObsTheme,
    #[serde(alias = "obsProgress")]
    pub obs_progress: bool,
    #[serde(alias = "obsHidePaused")]
    pub obs_hide_paused: bool,
    #[serde(alias = "obsTxt")]
    pub obs_txt: bool,
    #[serde(alias = "obsTxtPath")]
    pub obs_txt_path: String,
    #[serde(alias = "obsTemplate")]
    pub obs_template: String,
    pub tray_left_click: TrayLeftClick,
    pub disable_local_hotkeys: bool,
    pub local_hotkeys: BTreeMap<String, String>,
    pub volume_boost_200: bool,
    pub playlist_folders: Vec<PlaylistFolder>,
    pub mini_player_karaoke: bool,
    pub show_stars_background: bool,
    pub hide_flowdeck_sides: bool,
    pub queue_panel_pinned: bool,
    pub hide_click_through_border: bool,
    pub lyrics_visualizer_style: LyricsVisualizerStyle,
    pub search_tiles_always_show_labels: bool,
    pub skipped_update_version: Option<String>,
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self {
            scheme: Scheme::Dark,
            accent_color: DEFAULT_ACCENT.to_owned(),
            bg_primary: DEFAULT_BG.to_owned(),
            theme_preset: ThemePreset::Soundcloud,
            cover_tint: false,
            cover_accent: false,
            live_background: true,
            custom_css: String::new(),
            custom_css_enabled: true,
            perf_mode: PerfMode::Beauty,
            perf_mode_user_set: false,
            perf_probed: false,
            background_image: String::new(),
            background_opacity: DEFAULT_BACKGROUND_OPACITY,
            background_dim: DEFAULT_BACKGROUND_DIM,
            background_blur: DEFAULT_BACKGROUND_BLUR,
            wallpaper_rotation: false,
            wallpaper_rotation_names: Vec::new(),
            wallpaper_rotation_minutes: DEFAULT_ROTATION_MINUTES,
            wallpaper_rotation_order: WallpaperRotationOrder::Sequence,
            wallhaven_api_key_set: false,
            sidebar_collapsed: false,
            startup_page: StartupPage::Home,
            close_action: CloseAction::Tray,
            keep_webview: false,
            ui_scale: DEFAULT_UI_SCALE,
            mini_player_opacity: None,
            mini_player_solid: false,
            mini_player_mode: MiniPlayerMode::Normal,
            mini_player_game_look: MiniPlayerGameLook::Compact,
            mini_player_game_animations: false,
            track_columns: TrackColumns::default(),
            pinned_playlists: Vec::new(),
            pinned_artists: Vec::new(),
            interface_font: InterfaceFont::Inter,
            custom_font_name: String::new(),
            custom_font_file: String::new(),
            layouts: Layouts::default(),
            player_seek_style: PlayerSeekStyle::Waveform,
            deck_cover_opacity: DEFAULT_DECK_COVER_OPACITY,
            home_shelf_tab: HomeShelfTab::Liked,
            home_shelf_open: true,
            home_aside: HomeAside::Next,
            artist_wave_collapsed: false,
            share_listening_activity: true,
            global_hotkeys_enabled: false,
            global_hotkeys: GlobalHotkeys::default(),
            discord_rpc_enabled: true,
            discord_rpc_mode: DiscordRpcMode::Track,
            discord_rpc_status: DiscordRpcStatus::Track,
            discord_rpc_show_button: true,
            discord_rpc_hide_paused: false,
            discord_rpc_lyrics: false,
            lyrics_local_autosync: true,
            auto_download_likes: false,
            obs_enabled: false,
            obs_server: true,
            obs_port: DEFAULT_OBS_PORT,
            obs_theme: ObsTheme::Card,
            obs_progress: true,
            obs_hide_paused: false,
            obs_txt: false,
            obs_txt_path: String::new(),
            obs_template: OBS_TEMPLATE.to_owned(),
            tray_left_click: TrayLeftClick::MiniPlayer,
            disable_local_hotkeys: false,
            local_hotkeys: BTreeMap::new(),
            volume_boost_200: false,
            playlist_folders: Vec::new(),
            mini_player_karaoke: false,
            show_stars_background: true,
            hide_flowdeck_sides: false,
            queue_panel_pinned: false,
            hide_click_through_border: false,
            lyrics_visualizer_style: LyricsVisualizerStyle::Bars,
            search_tiles_always_show_labels: true,
            skipped_update_version: None,
        }
    }
}
