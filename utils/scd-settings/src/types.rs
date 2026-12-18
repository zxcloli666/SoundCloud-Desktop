use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::columns::TrackColumns;
use crate::enums::{
    CloseAction, DiscordRpcMode, DiscordRpcStatus, HomeAside, HomeShelfTab, InterfaceFont,
    MiniPlayerGameLook, MiniPlayerMode, ObsTheme, PerfMode, PlayerSeekStyle, Scheme, StartupPage,
    ThemePreset, WallpaperRotationOrder,
};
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
#[serde(rename_all = "camelCase", default)]
pub struct DesktopSettings {
    pub scheme: Scheme,
    pub accent_color: String,
    pub bg_primary: String,
    pub theme_preset: ThemePreset,
    pub cover_tint: bool,
    pub cover_accent: bool,
    pub live_background: bool,
    pub custom_css: String,
    pub custom_css_enabled: bool,
    pub perf_mode: PerfMode,
    pub perf_mode_user_set: bool,
    pub perf_probed: bool,
    pub background_image: String,
    pub background_opacity: f64,
    pub background_dim: f64,
    pub background_blur: u8,
    pub wallpaper_rotation: bool,
    pub wallpaper_rotation_names: Vec<String>,
    pub wallpaper_rotation_minutes: u16,
    pub wallpaper_rotation_order: WallpaperRotationOrder,
    pub wallhaven_api_key_set: bool,
    pub sidebar_collapsed: bool,
    pub startup_page: StartupPage,
    pub close_action: CloseAction,
    pub ui_scale: u16,
    pub mini_player_opacity: Option<f64>,
    pub mini_player_solid: bool,
    pub mini_player_mode: MiniPlayerMode,
    pub mini_player_game_look: MiniPlayerGameLook,
    pub mini_player_game_animations: bool,
    pub track_columns: TrackColumns,
    pub pinned_playlists: Vec<PinnedPlaylist>,
    pub pinned_artists: Vec<PinnedArtist>,
    pub interface_font: InterfaceFont,
    pub custom_font_name: String,
    pub custom_font_file: String,
    pub layouts: Layouts,
    pub player_seek_style: PlayerSeekStyle,
    pub deck_cover_opacity: f64,
    pub home_shelf_tab: HomeShelfTab,
    pub home_shelf_open: bool,
    pub home_aside: HomeAside,
    pub artist_wave_collapsed: bool,
    pub share_listening_activity: bool,
    pub global_hotkeys_enabled: bool,
    pub global_hotkeys: GlobalHotkeys,
    pub discord_rpc_enabled: bool,
    pub discord_rpc_mode: DiscordRpcMode,
    pub discord_rpc_status: DiscordRpcStatus,
    pub discord_rpc_show_button: bool,
    pub discord_rpc_hide_paused: bool,
    pub discord_rpc_lyrics: bool,
    pub obs_enabled: bool,
    pub obs_server: bool,
    pub obs_port: u16,
    pub obs_theme: ObsTheme,
    pub obs_progress: bool,
    pub obs_hide_paused: bool,
    pub obs_txt: bool,
    pub obs_txt_path: String,
    pub obs_template: String,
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
            obs_enabled: false,
            obs_server: true,
            obs_port: DEFAULT_OBS_PORT,
            obs_theme: ObsTheme::Card,
            obs_progress: true,
            obs_hide_paused: false,
            obs_txt: false,
            obs_txt_path: String::new(),
            obs_template: OBS_TEMPLATE.to_owned(),
        }
    }
}
