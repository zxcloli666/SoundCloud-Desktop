use sc_library::{ReactionValue, TrackRating};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::rich_text::RichTextPart;

pub const UI_TRACK_HERO_KEY: &str = "ui.track_hero";
pub const UI_TRACK_PLAY_KEY: &str = "ui.track_play";
pub const UI_TRACK_LIKE_KEY: &str = "ui.track_like";
pub const UI_TRACK_WAVEFORM_KEY: &str = "ui.track_waveform";
pub const UI_TRACK_LINER_KEY: &str = "ui.track_liner";
pub const UI_TRACK_LYRICS_KEY: &str = "ui.track_lyrics";
pub const UI_TRACK_SIMILAR_KEY: &str = "ui.track_similar";
pub const UI_TRACK_COMMENTS_KEY: &str = "ui.track_comments";
pub const UI_TRACK_SLEEVE_KEY: &str = "ui.track_sleeve";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackLinkItem {
    pub name: String,
    pub target: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackPrimaryArtist {
    pub name: String,
    pub avatar_url: Option<String>,
    pub target: Option<String>,
    pub enriched: bool,
    pub verified: bool,
    pub confidence: Option<f64>,
    pub upload_kind: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackHeroView {
    pub urn: Option<String>,
    pub loaded: bool,
    pub loading: bool,
    pub error: Option<String>,
    pub offline_copy: bool,
    pub title: String,
    pub raw_title: String,
    pub cover_url: Option<String>,
    pub permalink_url: Option<String>,
    pub genre: Option<String>,
    pub year: Option<u32>,
    pub album_title: Option<String>,
    pub album_target: Option<String>,
    pub glow: Vec<String>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    #[ts(type = "number | null")]
    pub full_duration_ms: Option<u64>,
    pub locked: bool,
    pub playable: bool,
    pub is_owner: bool,
    pub sharing: String,
    pub rating: Option<TrackRating>,
    pub has_video: bool,
    pub primary_artist: TrackPrimaryArtist,
    pub feat_artists: Vec<TrackLinkItem>,
    pub remixers: Vec<TrackLinkItem>,
    pub producers: Vec<TrackLinkItem>,
    pub uploader: Option<TrackLinkItem>,
    pub description: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackPlayView {
    pub urn: Option<String>,
    pub is_current: bool,
    pub is_playing: bool,
    pub has_video: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackLikeView {
    pub urn: Option<String>,
    pub liked: bool,
    pub superliked: bool,
    pub disliked: bool,
    #[ts(type = "number | null")]
    pub likes_count: Option<u64>,
    pub in_playlist: bool,
    pub saved_offline: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MomentEmojiCount {
    pub value_urn: String,
    pub emoji: String,
    pub count: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MomentMarkView {
    pub slot: u32,
    pub second: u32,
    pub pct: f64,
    pub emoji: String,
    pub total: u32,
    pub own: bool,
    pub breakdown: Vec<MomentEmojiCount>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WaveVoiceDotView {
    pub slot: u32,
    pub timestamp_ms: u32,
    pub pct: f64,
    pub avatar_url: Option<String>,
    pub username: String,
    pub body: String,
    pub count: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackWaveformView {
    pub urn: Option<String>,
    pub bars: Vec<f32>,
    pub loading: bool,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub moment_marks: Vec<MomentMarkView>,
    pub voice_dots: Vec<WaveVoiceDotView>,
    pub reaction_values: Vec<ReactionValue>,
    pub mobile_buttons: bool,
    pub floating_comments: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TrackCreditKind {
    Album,
    Released,
    Language,
    FullLength,
    Isrc,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackCreditItem {
    pub kind: TrackCreditKind,
    pub value: String,
    pub target: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackLinerView {
    pub urn: Option<String>,
    #[ts(type = "number | null")]
    pub plays: Option<u64>,
    #[ts(type = "number | null")]
    pub likes: Option<u64>,
    #[ts(type = "number | null")]
    pub reposts: Option<u64>,
    #[ts(type = "number | null")]
    pub comments: Option<u64>,
    pub description: Option<String>,
    pub description_parts: Vec<RichTextPart>,
    pub credits: Vec<TrackCreditItem>,
    pub tags: Vec<String>,
    pub max_seconds: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TrackLyricsTab {
    #[default]
    Lyrics,
    Comments,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackLyricsView {
    pub urn: Option<String>,
    pub open: bool,
    pub tab: TrackLyricsTab,
}
