use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::catalog::{CatalogTheme, RevokedTheme};
use crate::custom_assets::CssAssetItem;
use crate::records::InstalledTheme;

pub const CATALOG_KEY: &str = "themes.catalog";
pub const INSTALLED_KEY: &str = "themes.installed";
pub const ACTIVE_KEY: &str = "themes.active";
pub const TRIAL_KEY: &str = "themes.trial";
pub const CUSTOM_CSS_KEY: &str = "themes.custom_css";
pub const CSS_ASSETS_KEY: &str = "themes.css_assets";
pub const FONT_KEY: &str = "themes.font";
pub const LOOK_KEY: &str = "themes.look";
pub const ERROR_KEY: &str = "themes.error";
pub const NOTICE_EVENT: &str = "themes.notice";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum CatalogStatus {
    #[default]
    Idle,
    Loading,
    Ready,
    Error,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct CatalogSlice {
    pub status: CatalogStatus,
    #[ts(type = "number")]
    pub checked_at: u64,
    pub rev: Option<String>,
    pub generated: Option<String>,
    pub themes: Vec<CatalogTheme>,
    pub revoked: Vec<RevokedTheme>,
    pub busy: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct InstalledSlice {
    pub items: BTreeMap<String, InstalledTheme>,
    pub active_id: Option<String>,
    pub enabled: bool,
    pub auto_update: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ActiveThemeSlice {
    pub id: Option<String>,
    pub name: Option<String>,
    pub version: Option<String>,
    pub hash: Option<String>,
    pub css: String,
    pub asset_base: String,
    pub trying: bool,
    pub verifying: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct TrialState {
    pub id: String,
    pub name: String,
    pub version: String,
    pub hash: String,
    #[ts(type = "number")]
    pub until_ms: u64,
    pub remaining_secs: u32,
    pub total_secs: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct TrialSlice {
    pub active: Option<TrialState>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct CustomCssSlice {
    pub css: String,
    pub enabled: bool,
    pub suppressed: bool,
    pub blocked_count: u32,
    pub asset_base: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct CssAssetsSlice {
    pub items: Vec<CssAssetItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ThemeNoticeKind {
    Updated,
    Revoked,
    DownloadFailed,
    CheckFailed,
    BreaksUi,
    CrashOff,
    SafeModeOff,
    SafeModeOn,
    SafeModeRelaunch,
    CssAssetType,
    CssAssetSize,
    CssAssetFailed,
    FontUploadFailed,
    MiniPlayerFallback,
}

impl ThemeNoticeKind {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Updated => "themes.updated",
            Self::Revoked => "themes.revoked",
            Self::DownloadFailed => "themes.download_failed",
            Self::CheckFailed => "themes.check_failed",
            Self::BreaksUi => "themes.breaks_ui",
            Self::CrashOff => "themes.crash_off",
            Self::SafeModeOff => "themes.safe_mode_off",
            Self::SafeModeOn => "themes.safe_mode_on",
            Self::SafeModeRelaunch => "themes.safe_mode_relaunch",
            Self::CssAssetType => "themes.css_asset_type",
            Self::CssAssetSize => "themes.css_asset_size",
            Self::CssAssetFailed => "themes.css_asset_failed",
            Self::FontUploadFailed => "themes.font_upload_failed",
            Self::MiniPlayerFallback => "themes.mini_player_fallback",
        }
    }

    pub fn is_error(self) -> bool {
        matches!(
            self,
            Self::DownloadFailed
                | Self::CheckFailed
                | Self::BreaksUi
                | Self::CrashOff
                | Self::CssAssetType
                | Self::CssAssetSize
                | Self::CssAssetFailed
                | Self::FontUploadFailed
                | Self::MiniPlayerFallback
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ThemeNoticeAction {
    Rollback,
    Enable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ThemeNotice {
    pub kind: ThemeNoticeKind,
    pub theme_id: Option<String>,
    pub theme_name: Option<String>,
    pub i18n_key: String,
    pub message: String,
    pub action: Option<ThemeNoticeAction>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ThemeErrorSlice {
    pub last: Option<ThemeNotice>,
}
