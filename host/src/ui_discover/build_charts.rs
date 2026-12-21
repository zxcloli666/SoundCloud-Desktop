use sc_app::Store;
use sc_library::{DiscoverChartResponse, DiscoverChartWindow, ListKey};
use sc_model::Track;
use sc_model::display::track_display;
use serde_json::Value;

use super::types_charts::{DiscoverChartItemView, DiscoverChartsView};
use crate::ui_collection::helpers::non_empty;
use crate::ui_library::layout::read_list;
use crate::ui_menu::track_meta::{artist_route, read_reaction};

pub(crate) const CHARTS_LIMIT: u16 = 50;

pub(crate) fn charts_key(window: DiscoverChartWindow) -> ListKey {
    ListKey::DiscoverCharts {
        window,
        limit: Some(CHARTS_LIMIT),
    }
}

pub(crate) fn build_charts(store: &Store, window: DiscoverChartWindow) -> DiscoverChartsView {
    let key = charts_key(window);
    let present = store.get(&key.family_key()).is_some();
    let list = read_list(store, &key);
    let charts = list
        .page
        .as_ref()
        .and_then(|p| p.get("charts"))
        .and_then(|v| serde_json::from_value::<DiscoverChartResponse>(v.clone()).ok());

    let (playing_urn, playing) = read_player_now(store);
    let Some(charts) = charts else {
        return DiscoverChartsView {
            window,
            loading: (list.loading || list.fetching || !present) && list.error.is_none(),
            computed_at: None,
            items: Vec::new(),
            playing_urn,
            playing,
        };
    };

    build_charts_from_response(store, window, charts, playing_urn, playing)
}

fn build_charts_from_response(
    store: &Store,
    window: DiscoverChartWindow,
    charts: DiscoverChartResponse,
    playing_urn: Option<String>,
    playing: bool,
) -> DiscoverChartsView {
    let items = charts
        .items
        .into_iter()
        .filter_map(|item| {
            let explicit = read_explicit(&item.track);
            let track = serde_json::from_value::<Track>(item.track).ok()?;
            let disp = track_display(&track);
            let title = if disp.title.is_empty() {
                track.title.clone()
            } else {
                disp.title
            };
            let artist = if disp.artist_line.is_empty() {
                track.user.username.clone()
            } else {
                disp.artist_line
            };
            let cover_raw = non_empty(track.artwork_url.as_deref())
                .or_else(|| non_empty(track.user.avatar_url.as_deref()));
            let is_playing = playing && playing_urn.as_deref() == Some(track.urn.as_str());
            let liked = read_reaction(store, &track.urn).0 || track.user_favorite.unwrap_or(false);
            let rank_delta = item.prev_rank.map(|prev| prev as i16 - item.rank as i16);
            Some(DiscoverChartItemView {
                rank: item.rank,
                prev_rank: item.prev_rank,
                rank_delta,
                is_new: item.prev_rank.is_none(),
                unique_listeners: item.unique_listeners,
                capped_plays: item.capped_plays,
                artist_route: artist_route(&track),
                urn: track.urn,
                title,
                artist,
                cover_raw,
                duration_ms: u64::from(track.duration),
                explicit,
                liked,
                playing: is_playing,
            })
        })
        .collect();

    DiscoverChartsView {
        window,
        loading: false,
        computed_at: charts.computed_at,
        items,
        playing_urn,
        playing,
    }
}

pub(crate) fn read_charts_tracks(store: &Store, window: DiscoverChartWindow) -> Vec<Track> {
    let key = charts_key(window);
    let list = read_list(store, &key);
    let Some(charts) = list
        .page
        .as_ref()
        .and_then(|p| p.get("charts"))
        .and_then(|v| serde_json::from_value::<DiscoverChartResponse>(v.clone()).ok())
    else {
        return Vec::new();
    };
    charts
        .items
        .into_iter()
        .filter_map(|item| serde_json::from_value::<Track>(item.track).ok())
        .collect()
}

fn read_player_now(store: &Store) -> (Option<String>, bool) {
    let Some(now) = store.get(sc_player::NOW_KEY) else {
        return (None, false);
    };
    let urn = now
        .value
        .get("track")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let playing = now
        .value
        .get("playing")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    (urn, playing)
}

fn read_explicit(track: &Value) -> bool {
    track
        .pointer("/publisher_metadata/explicit")
        .and_then(Value::as_bool)
        .or_else(|| track.get("explicit").and_then(Value::as_bool))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use sc_app::Store;
    use sc_library::{DiscoverChartResponse, DiscoverChartWindow};
    use serde_json::json;

    use super::{build_charts, build_charts_from_response};

    #[test]
    fn empty_store_reports_loading_charts_view() {
        let store = Store::new(16);
        let view = build_charts(&store, DiscoverChartWindow::D7);
        assert_eq!(view.window, DiscoverChartWindow::D7);
        assert!(view.loading);
        assert!(view.items.is_empty());
    }

    #[test]
    fn builds_charts_view_with_deltas_and_player_state() {
        let store = Store::new(16);
        let charts: DiscoverChartResponse = serde_json::from_value(json!({
            "window": "7d",
            "computed_at": "2026-12-20T00:00:00Z",
            "items": [
                {
                    "rank": 1,
                    "prev_rank": 3,
                    "unique_listeners": 120,
                    "capped_plays": 450,
                    "track": {
                        "id": 101,
                        "urn": "soundcloud:tracks:101",
                        "title": "First Song",
                        "duration": 180000,
                        "artwork_url": "https://cdn.example/1.jpg",
                        "publisher_metadata": { "explicit": true },
                        "user": { "id": 1, "urn": "soundcloud:users:1", "username": "Artist One" }
                    }
                },
                {
                    "rank": 2,
                    "prev_rank": null,
                    "unique_listeners": 80,
                    "capped_plays": 210,
                    "track": {
                        "id": 102,
                        "urn": "soundcloud:tracks:102",
                        "title": "New Entry",
                        "duration": 140000,
                        "user_favorite": true,
                        "user": { "id": 2, "urn": "soundcloud:users:2", "username": "Artist Two" }
                    }
                }
            ]
        }))
        .unwrap();

        let view = build_charts_from_response(
            &store,
            DiscoverChartWindow::D7,
            charts,
            Some("soundcloud:tracks:101".into()),
            true,
        );
        assert_eq!(view.window, DiscoverChartWindow::D7);
        assert!(!view.loading);
        assert_eq!(view.computed_at.as_deref(), Some("2026-12-20T00:00:00Z"));
        assert!(view.playing);
        assert_eq!(view.playing_urn.as_deref(), Some("soundcloud:tracks:101"));
        assert_eq!(view.items.len(), 2);

        assert_eq!(view.items[0].rank, 1);
        assert_eq!(view.items[0].prev_rank, Some(3));
        assert_eq!(view.items[0].rank_delta, Some(2));
        assert!(!view.items[0].is_new);
        assert!(view.items[0].explicit);
        assert!(view.items[0].playing);
        assert!(!view.items[0].liked);

        assert_eq!(view.items[1].rank, 2);
        assert_eq!(view.items[1].rank_delta, None);
        assert!(view.items[1].is_new);
        assert!(!view.items[1].explicit);
        assert!(!view.items[1].playing);
        assert!(view.items[1].liked);
    }

    #[test]
    fn roundtrips_page_data_charts_without_dropping_listeners_or_prev_rank() {
        let store = Store::new(16);
        let charts: DiscoverChartResponse = serde_json::from_value(json!({
            "window": "7d",
            "computed_at": "2026-12-21T00:00:00Z",
            "items": [
                {
                    "rank": 1,
                    "prev_rank": 4,
                    "unique_listeners": 245,
                    "capped_plays": 610,
                    "track": {
                        "id": 201,
                        "urn": "soundcloud:tracks:201",
                        "title": "Roundtrip Song",
                        "duration": 195000,
                        "user": { "id": 1, "urn": "soundcloud:users:1", "username": "Artist One" }
                    }
                }
            ]
        }))
        .unwrap();
        let page = serde_json::to_value(sc_library::PageData::Charts { charts }).unwrap();
        let decoded: DiscoverChartResponse =
            serde_json::from_value(page.get("charts").unwrap().clone()).unwrap();

        let view =
            build_charts_from_response(&store, DiscoverChartWindow::D7, decoded, None, false);
        assert!(!view.loading);
        assert_eq!(view.computed_at.as_deref(), Some("2026-12-21T00:00:00Z"));
        assert_eq!(view.items.len(), 1);
        assert_eq!(view.items[0].rank, 1);
        assert_eq!(view.items[0].prev_rank, Some(4));
        assert_eq!(view.items[0].rank_delta, Some(3));
        assert!(!view.items[0].is_new);
        assert_eq!(view.items[0].unique_listeners, 245);
        assert_eq!(view.items[0].capped_plays, 610);
    }
}
