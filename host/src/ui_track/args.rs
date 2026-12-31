use sc_library::{ClusterId, Visibility};
use serde::Deserialize;
use ts_rs::TS;

use super::types::TrackLyricsTab;

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TrackMountArgs {
    pub urn: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TrackRetryScope {
    Track,
    Comments,
    Related,
    Similar,
    Lyrics,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TrackRetryArgs {
    pub scope: TrackRetryScope,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TrackSeekArgs {
    pub seconds: f64,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TrackReactMomentArgs {
    pub second: u32,
    pub value_urn: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TrackLyricsOpenArgs {
    pub open: bool,
    pub tab: Option<TrackLyricsTab>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TrackPostCommentArgs {
    pub body: String,
    #[serde(default)]
    pub at_playback: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TrackCommentUrnArgs {
    pub comment: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TrackLikeCommentArgs {
    pub comment: String,
    pub on: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TrackPlaySimilarArgs {
    pub cluster: ClusterId,
    pub urn: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TrackUrnArg {
    pub urn: String,
}

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TrackHoverArgs {
    pub urn: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TrackEditArgs {
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub genre: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TrackSharingArgs {
    pub sharing: Visibility,
}

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TrackSaveArgs {
    #[serde(default)]
    #[ts(optional)]
    pub effects: Option<sc_cache::ExportEffects>,
}
