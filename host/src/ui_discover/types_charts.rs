use sc_library::DiscoverChartWindow;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_DISCOVER_CHARTS_KEY: &str = "ui.discover_charts";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub struct DiscoverChartItemView {
    pub rank: u16,
    pub prev_rank: Option<u16>,
    pub rank_delta: Option<i16>,
    pub is_new: bool,
    pub unique_listeners: u32,
    pub capped_plays: u32,
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub artist_route: Option<String>,
    pub cover_raw: Option<String>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub explicit: bool,
    pub liked: bool,
    pub playing: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub struct DiscoverChartsView {
    pub window: DiscoverChartWindow,
    pub loading: bool,
    pub computed_at: Option<String>,
    pub items: Vec<DiscoverChartItemView>,
    pub playing_urn: Option<String>,
    pub playing: bool,
}

impl Default for DiscoverChartsView {
    fn default() -> Self {
        Self {
            window: DiscoverChartWindow::D7,
            loading: false,
            computed_at: None,
            items: Vec::new(),
            playing_urn: None,
            playing: false,
        }
    }
}
