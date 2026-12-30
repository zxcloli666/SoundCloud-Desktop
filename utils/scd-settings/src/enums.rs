use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Scheme {
    #[default]
    Dark,
    White,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreset {
    #[default]
    Soundcloud,
    Dark,
    Neon,
    Forest,
    Crimson,
    Custom,
}

impl ThemePreset {
    pub const BUILTINS: [Self; 5] = [
        Self::Soundcloud,
        Self::Dark,
        Self::Neon,
        Self::Forest,
        Self::Crimson,
    ];

    pub const fn colors(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Soundcloud => Some(("#ff5500", "#08080a")),
            Self::Dark => Some(("#ffffff", "#000000")),
            Self::Neon => Some(("#bf5af2", "#08060f")),
            Self::Forest => Some(("#22c55e", "#050e08")),
            Self::Crimson => Some(("#ff2d55", "#0c0507")),
            Self::Custom => None,
        }
    }

    pub const fn preview(self) -> Option<(&'static str, &'static str, &'static str)> {
        match self {
            Self::Soundcloud => Some(("#ff5500", "#08080a", "#141418")),
            Self::Dark => Some(("#ffffff", "#000000", "#111111")),
            Self::Neon => Some(("#bf5af2", "#08060f", "#141022")),
            Self::Forest => Some(("#22c55e", "#050e08", "#0c1a11")),
            Self::Crimson => Some(("#ff2d55", "#0c0507", "#1a0c10")),
            Self::Custom => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum PerfMode {
    Light,
    Medium,
    #[default]
    Beauty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum WallpaperRotationOrder {
    #[default]
    Sequence,
    Shuffle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum StartupPage {
    #[default]
    Home,
    Search,
    Library,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum CloseAction {
    #[default]
    Tray,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum InterfaceFont {
    #[default]
    Inter,
    Manrope,
    Onest,
    Golos,
    Montserrat,
    Rubik,
    Nunito,
    Raleway,
    Comfortaa,
    System,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum HomeShelfTab {
    #[default]
    Liked,
    Superliked,
    Releases,
    Artists,
    Playlists,
    History,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum HomeAside {
    #[default]
    Next,
    Wave,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum DiscordRpcMode {
    #[default]
    Track,
    Artist,
    Activity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum DiscordRpcStatus {
    App,
    #[default]
    Track,
    Artist,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ObsTheme {
    #[default]
    Card,
    Minimal,
    Vinyl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum MiniPlayerMode {
    #[default]
    Normal,
    Game,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum MiniPlayerGameLook {
    #[default]
    Compact,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum PlayerSeekStyle {
    #[default]
    Waveform,
    Bar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TrayLeftClick {
    #[default]
    MiniPlayer,
    ShowWindow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LyricsVisualizerStyle {
    #[default]
    Bars,
    TrapNation,
}
