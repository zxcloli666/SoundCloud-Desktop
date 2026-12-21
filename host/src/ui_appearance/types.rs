use sc_app::PickText;
use scd_settings::{
    InterfaceFont, LayoutScope, PinnedArtist, PinnedPlaylist, ThemePreset, Zone, ZoneIds,
};
use scd_themes::rules::ThemeScheme;
use scd_themes::slices::{CatalogStatus, ThemeNotice, TrialState};
use scd_wallpaper::{WallpaperSource, WallpaperSourceCaps};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_APPEARANCE_THEMES_KEY: &str = "ui.appearance_themes";
pub const UI_APPEARANCE_META_KEY: &str = "ui.appearance_meta";
pub const UI_APPEARANCE_ACTIONS_KEY: &str = "ui.appearance_actions";
pub const UI_LAYOUTS_KEY: &str = "ui.layouts";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PresetMetaView {
    pub id: ThemePreset,
    pub accent: String,
    pub bg: String,
    pub card: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct FontMetaView {
    pub id: InterfaceFont,
    pub label: String,
    pub family: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct WallpaperSourceMetaView {
    pub id: WallpaperSource,
    pub label: String,
    pub caps: WallpaperSourceCaps,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SliderRange {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub default: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct AppearanceMetaView {
    pub presets: Vec<PresetMetaView>,
    pub accents: Vec<String>,
    pub fonts: Vec<FontMetaView>,
    pub ui_scales: Vec<u16>,
    pub ui_scale_default: u16,
    pub wallpaper_dim: SliderRange,
    pub wallpaper_opacity: SliderRange,
    pub wallpaper_blur: SliderRange,
    pub deck_cover_opacity: SliderRange,
    pub mini_player_opacity: SliderRange,
    pub wallpaper_sources: Vec<WallpaperSourceMetaView>,
    pub wallpaper_colors: Vec<String>,
    pub rotation_minutes: Vec<u16>,
    pub default_rotation_minutes: u16,
    pub default_accent: String,
    pub default_bg: String,
    pub catalog_search_from: u32,
    pub font_name_max: u32,
    pub theme_guide_url: String,
    pub wallhaven_key_url: String,
    pub is_macos: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ThemeCatalogItemView {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author_name: Option<String>,
    pub author_github: Option<String>,
    pub version: String,
    pub installed_version: Option<String>,
    pub previous_version: Option<String>,
    pub min_app: Option<String>,
    pub compatible: bool,
    pub size: u32,
    pub accent: Option<String>,
    pub background: Option<String>,
    pub font: Option<String>,
    pub font_family: Option<String>,
    pub scheme: Option<ThemeScheme>,
    pub preview_url: Option<String>,
    pub mini_preview_url: Option<String>,
    pub mini_preview_game_url: Option<String>,
    pub has_mini_player: bool,
    pub installed: bool,
    pub active: bool,
    pub trying: bool,
    pub pinned: bool,
    pub has_update: bool,
    pub can_rollback: bool,
    pub is_broken: bool,
    pub can_apply: bool,
    pub locked: bool,
    pub in_catalog: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct AppearanceThemesView {
    pub status: CatalogStatus,
    pub enabled: bool,
    pub auto_update: bool,
    pub active_id: Option<String>,
    pub plain: bool,
    pub busy: Option<String>,
    pub open_id: Option<String>,
    pub guide_url: String,
    pub error: Option<ThemeNotice>,
    pub trial: Option<TrialState>,
    pub items: Vec<ThemeCatalogItemView>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct AppearanceActionsView {
    pub wallpaper_downloading_url: bool,
    pub wallpaper_picking_id: Option<String>,
    pub wallpaper_picking_file: bool,
    pub font_picking: bool,
    pub font_upload_failed: bool,
    pub render_mode_saving: bool,
    pub render_mode_restarting: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LayoutItemView {
    pub id: String,
    pub hidden: bool,
    pub locked: bool,
    pub fixed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SurfaceItemView {
    pub id: String,
    pub hidden: bool,
    pub zone: Zone,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SurfaceLayoutView {
    pub entries: Vec<SurfaceItemView>,
    pub zones: ZoneIds,
    pub all_zones: ZoneIds,
    pub is_default: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LayoutsView {
    pub sidebar: Vec<LayoutItemView>,
    pub quick: Vec<LayoutItemView>,
    pub library: Vec<LayoutItemView>,
    pub home: Vec<LayoutItemView>,
    pub stations: Vec<LayoutItemView>,
    pub player: SurfaceLayoutView,
    pub deck: SurfaceLayoutView,
    pub sidebar_default: bool,
    pub library_default: bool,
    pub home_default: bool,
    pub player_default: bool,
    pub deck_default: bool,
    pub pinned_playlists: Vec<PinnedPlaylist>,
    pub pinned_artists: Vec<PinnedArtist>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AppearanceThemeIdArgs {
    pub id: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AppearanceWallpaperDownloadArgs {
    pub url: String,
    #[serde(default)]
    #[ts(optional)]
    pub hit_id: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AppearancePickDialogArgs {
    #[serde(default)]
    #[ts(optional)]
    pub dialog: Option<PickText>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AppearanceLayoutMoveArgs {
    pub scope: LayoutScope,
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AppearanceLayoutToggleArgs {
    pub scope: LayoutScope,
    pub id: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AppearanceLayoutPlaceArgs {
    pub scope: LayoutScope,
    pub id: String,
    pub zone: Zone,
    #[serde(default)]
    #[ts(optional)]
    pub before: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum LayoutResetGroup {
    Sidebar,
    Library,
    Home,
    Player,
    Deck,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AppearanceLayoutResetGroupArgs {
    pub group: LayoutResetGroup,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AppearanceRenderModeArgs {
    pub software: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AppearanceCustomFontNameArgs {
    pub name: String,
    #[serde(default)]
    #[ts(optional)]
    pub immediate: Option<bool>,
}
