use sc_app::PickText;
use sc_cache::{ExportEffects, ExportFormat};
use sc_library::{OrderTarget, StatsPeriod};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::releases::ReleaseFeedFilter;
use super::types::LibrarySection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LibraryMountMode {
    None,
    Hub,
    Collection,
    Releases,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibraryMountArgs {
    pub mode: LibraryMountMode,
    #[serde(default)]
    #[ts(optional)]
    pub section: Option<LibrarySection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibraryGenreArgs {
    #[serde(default)]
    pub genre: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibraryFilterArgs {
    pub query: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibraryGenresArgs {
    pub genres: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibraryExportLikesArgs {
    pub format: ExportFormat,
    #[serde(default)]
    #[ts(optional)]
    pub effects: Option<ExportEffects>,
    #[serde(default)]
    #[ts(optional)]
    pub dialog: Option<PickText>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibraryStatsPeriodArgs {
    pub period: StatsPeriod,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LibraryPlaySource {
    Fresh,
    Continue,
    HubLikes,
    HubSuperlikes,
    HubLocal,
    Likes,
    Superlikes,
    Dislikes,
    History,
    StatsTop,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibraryPlayTrackArgs {
    pub source: LibraryPlaySource,
    pub urn: String,
    #[serde(default)]
    #[ts(optional)]
    pub row_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LibraryPlayAllSource {
    Fresh,
    Superlikes,
    StatsTop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibraryPlayAllArgs {
    pub source: LibraryPlayAllSource,
    #[serde(default)]
    pub shuffle: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibraryPlayPlaylistArgs {
    pub urn: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibrarySectionArgs {
    pub section: LibrarySection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LibraryRefreshScope {
    Hub,
    Fresh,
    Collection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibraryRefreshArgs {
    pub scope: LibraryRefreshScope,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LibraryOrderSection {
    Likes,
    Superlikes,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibraryReorderArgs {
    pub section: LibraryOrderSection,
    pub urn: String,
    pub target: OrderTarget,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibraryResetOrderArgs {
    pub section: LibraryOrderSection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibraryReleasesFilterArgs {
    pub filter: ReleaseFeedFilter,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LibraryPlayReleaseAlbumArgs {
    #[serde(default)]
    #[ts(optional)]
    pub album_id: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub sc_playlist_urn: Option<String>,
}
