use sc_library::{ClusterId, TrackRating};
use serde::Serialize;
use ts_rs::TS;

use super::rich_text::RichTextPart;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackSimilarCardItem {
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub artist_target: Option<String>,
    pub artwork_url: Option<String>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub locked: bool,
    pub has_video: bool,
    pub rating: Option<TrackRating>,
    pub liked: bool,
    pub superliked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackNeighborCardItem {
    pub artist_id: String,
    pub artist_name: String,
    pub avatar_url: Option<String>,
    pub track_urn: String,
    pub track_title: String,
    pub artwork_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackSimilarClusterView {
    pub id: ClusterId,
    pub tracks: Vec<TrackSimilarCardItem>,
    pub neighbors: Vec<TrackNeighborCardItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackSimilarView {
    pub urn: Option<String>,
    pub loading: bool,
    pub wave_playing: bool,
    pub can_play_wave: bool,
    pub clusters: Vec<TrackSimilarClusterView>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackCommentItem {
    pub urn: String,
    #[ts(type = "number")]
    pub id: i64,
    pub body: String,
    pub body_parts: Vec<RichTextPart>,
    pub created_at: String,
    pub age_label: Option<String>,
    pub timestamp_ms: Option<u32>,
    pub timestamp_label: Option<String>,
    pub timestamp_sec: Option<f64>,
    pub author_urn: String,
    pub author_name: String,
    pub author_avatar_url: Option<String>,
    pub author_avatar_proxy: Option<String>,
    pub author_initials: String,
    pub can_delete: bool,
    pub pending: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackCommentsView {
    pub urn: Option<String>,
    #[ts(type = "number | null")]
    pub total_count: Option<u64>,
    pub loading: bool,
    pub loading_more: bool,
    pub posting: bool,
    pub has_more: bool,
    pub error: Option<String>,
    pub mobile_buttons: bool,
    pub max_seconds: f64,
    pub items: Vec<TrackCommentItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackUploaderView {
    pub urn: String,
    pub username: String,
    pub avatar_url: Option<String>,
    #[ts(type = "number | null")]
    pub followers_count: Option<u64>,
    #[ts(type = "number | null")]
    pub track_count: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackFavoriterItem {
    pub urn: String,
    pub username: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackRelatedItem {
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub artist_target: Option<String>,
    pub artwork_url: Option<String>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    #[ts(type = "number | null")]
    pub plays: Option<u64>,
    pub locked: bool,
    pub has_video: bool,
    pub rating: Option<TrackRating>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackSleeveView {
    pub urn: Option<String>,
    #[ts(type = "`ui_selection:${string}` | null")]
    pub selection_key: Option<String>,
    pub uploader: Option<TrackUploaderView>,
    pub favoriters: Vec<TrackFavoriterItem>,
    pub favoriters_extra: u32,
    pub related_loading: bool,
    pub related: Vec<TrackRelatedItem>,
}
