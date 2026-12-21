use scd_settings::WallpaperRotationOrder;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct WallpaperState {
    pub name: Option<String>,
    pub url: Option<String>,
    pub opacity: f64,
    pub dim: f64,
    pub blur: u8,
    #[serde(alias = "followingDesktop")]
    pub following_desktop: bool,
    #[serde(alias = "desktopAvailable")]
    pub desktop_available: bool,
    #[serde(alias = "desktopProbing")]
    pub desktop_probing: bool,
    #[serde(alias = "desktopLost")]
    pub desktop_lost: bool,
    pub rotation: bool,
    #[serde(alias = "rotationNames")]
    pub rotation_names: Vec<String>,
    #[serde(alias = "rotationMinutes")]
    pub rotation_minutes: u16,
    #[serde(alias = "rotationOrder")]
    pub rotation_order: WallpaperRotationOrder,
    #[serde(alias = "wallhavenKeySet")]
    pub wallhaven_key_set: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct WallpaperItem {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum WallpaperSource {
    #[default]
    Wallhaven,
    Pinterest,
    Konachan,
    Safebooru,
}

pub const WALLPAPER_COLORS: [&str; 29] = [
    "660000", "990000", "cc0000", "cc3333", "ea4c88", "993399", "663399", "333399", "0066cc",
    "0099cc", "66cccc", "77cc33", "669900", "336600", "666600", "999900", "cccc33", "ffff00",
    "ffcc33", "ff9900", "ff6600", "cc6633", "996633", "663300", "000000", "999999", "cccccc",
    "ffffff", "424153",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct WallpaperSourceCaps {
    pub category: bool,
    pub color: bool,
    #[serde(alias = "tagBased")]
    pub tag_based: bool,
    pub adult: bool,
    #[serde(alias = "adultNeedsKey")]
    pub adult_needs_key: bool,
}

impl WallpaperSource {
    pub const ALL: [Self; 4] = [
        Self::Wallhaven,
        Self::Pinterest,
        Self::Konachan,
        Self::Safebooru,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Wallhaven => "wallhaven",
            Self::Pinterest => "pinterest",
            Self::Konachan => "konachan",
            Self::Safebooru => "safebooru",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Wallhaven => "Wallhaven",
            Self::Pinterest => "Pinterest",
            Self::Konachan => "Konachan",
            Self::Safebooru => "Safebooru",
        }
    }

    pub const fn caps(self) -> WallpaperSourceCaps {
        match self {
            Self::Wallhaven => WallpaperSourceCaps {
                category: true,
                color: true,
                tag_based: false,
                adult: true,
                adult_needs_key: true,
            },
            Self::Pinterest => WallpaperSourceCaps {
                category: false,
                color: false,
                tag_based: false,
                adult: false,
                adult_needs_key: false,
            },
            Self::Konachan => WallpaperSourceCaps {
                category: false,
                color: false,
                tag_based: true,
                adult: true,
                adult_needs_key: false,
            },
            Self::Safebooru => WallpaperSourceCaps {
                category: false,
                color: false,
                tag_based: true,
                adult: false,
                adult_needs_key: false,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum WallpaperCategory {
    #[default]
    Anime,
    General,
    People,
}

impl WallpaperCategory {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Anime => "anime",
            Self::General => "general",
            Self::People => "people",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct WallpaperSearchQuery {
    #[serde(default)]
    pub source: WallpaperSource,
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    #[ts(optional)]
    pub category: Option<WallpaperCategory>,
    #[serde(default)]
    #[ts(optional)]
    pub color: Option<String>,
    #[serde(default)]
    pub adult: bool,
}

impl WallpaperSearchQuery {
    pub fn key(&self) -> String {
        let q = self.query.trim();
        let cat = match self.source {
            WallpaperSource::Wallhaven => self.category.unwrap_or_default().as_str(),
            _ => "",
        };
        let color = match self.source {
            WallpaperSource::Wallhaven => self
                .color
                .as_deref()
                .map(|c| c.trim().trim_start_matches('#').to_ascii_lowercase())
                .unwrap_or_default(),
            _ => String::new(),
        };
        let adult = match self.source {
            WallpaperSource::Wallhaven | WallpaperSource::Konachan if self.adult => "adult",
            _ => "sfw",
        };
        format!("{}|{cat}|{color}|{adult}|{q}", self.source.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct WallpaperHit {
    pub id: String,
    pub thumb: String,
    #[serde(alias = "thumbUrl")]
    pub thumb_url: String,
    pub full: String,
    pub resolution: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum SearchStatus {
    Loading,
    Ready,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SearchError {
    InvalidUrl,
    Unauthorized,
    RateLimited,
    BadResponse,
    Network,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct WallpaperSearchState {
    pub key: String,
    pub source: WallpaperSource,
    pub query: String,
    pub category: Option<WallpaperCategory>,
    pub color: Option<String>,
    pub adult: bool,
    pub items: Vec<WallpaperHit>,
    pub cursor: Option<String>,
    pub status: SearchStatus,
    pub error: Option<SearchError>,
    #[serde(alias = "adultActive")]
    pub adult_active: bool,
    #[serde(alias = "adultNeedsKey")]
    pub adult_needs_key: bool,
}
