use sc_library::TrackRating;
use sc_player::QueueContextKind;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_QUEUE_HEAD_KEY: &str = "ui.queue_head";
pub const UI_QUEUE_LIST_KEY: &str = "ui.queue_list";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum QueueGroup {
    Added,
    Context,
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum QueueRowTone {
    Played,
    Now,
    Next,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct QueueHeadView {
    pub empty: bool,
    pub has_tracks: bool,
    pub upcoming_count: usize,
    #[ts(type = "number")]
    pub upcoming_duration_ms: u64,
    pub autoplay: bool,
    pub starting_wave: bool,
    pub context_kind: Option<QueueContextKind>,
    pub playlist_title: Option<String>,
    pub prev_cover_raw: Option<String>,
    pub next_cover_raw: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum QueueListItem {
    Played {
        key: String,
        y: u32,
        height: u32,
        count: usize,
        open: bool,
    },
    Section {
        key: String,
        y: u32,
        height: u32,
        group: QueueGroup,
        count: usize,
        autoplay: bool,
    },
    #[serde(rename_all = "snake_case")]
    Track {
        key: String,
        y: u32,
        height: u32,
        index: usize,
        urn: String,
        title: String,
        artist: String,
        artist_route: Option<String>,
        cover_raw: Option<String>,
        #[ts(type = "number")]
        duration_ms: u64,
        rating: Option<TrackRating>,
        liked: bool,
        superliked: bool,
        has_video: bool,
        local: bool,
        tone: QueueRowTone,
        group: QueueGroup,
        sortable: bool,
    },
    Hint {
        key: String,
        y: u32,
        height: u32,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct QueueListView {
    pub played_open: bool,
    pub total_height: u32,
    pub items: Vec<QueueListItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct QueuePlayedArgs {
    pub open: bool,
}
