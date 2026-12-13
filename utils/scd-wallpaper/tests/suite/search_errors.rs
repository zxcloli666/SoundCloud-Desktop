use crate::common;

use std::collections::HashMap;

use common::{FakeRelay, Harness};
use scd_wallpaper::{
    SEARCH_FAMILY, SearchError, SearchStatus, WallpaperConfig, WallpaperSearchQuery,
    WallpaperSource,
};
use serde_json::json;

#[tokio::test]
async fn search_error_codes_map_provider_failures() {
    let relay = FakeRelay::start(|req| {
        let parsed = url::Url::parse(&req.target_url).unwrap();
        let params: HashMap<String, String> = parsed.query_pairs().into_owned().collect();
        match params.get("q").map(String::as_str) {
            Some("auth") => (401, "application/json".to_owned(), b"{}".to_vec()),
            Some("limit") => (429, "application/json".to_owned(), b"{}".to_vec()),
            Some("broken") => (200, "application/json".to_owned(), b"not-json".to_vec()),
            _ => (502, "text/plain".to_owned(), b"bad gateway".to_vec()),
        }
    })
    .await;

    let harness = Harness::with_upstream(WallpaperConfig::disabled(), relay.url.clone());

    let cases = [
        ("auth", SearchError::Unauthorized, "unauthorized"),
        ("limit", SearchError::RateLimited, "rate_limited"),
        ("broken", SearchError::BadResponse, "bad_response"),
        ("down", SearchError::Network, "network"),
    ];
    for (term, expected_enum, expected_json) in cases {
        let query = WallpaperSearchQuery {
            source: WallpaperSource::Wallhaven,
            query: term.to_owned(),
            category: None,
            color: None,
            adult: false,
        };
        let err = harness
            .wallpaper
            .search(query.clone(), None, false)
            .await
            .unwrap_err();
        assert_eq!(err.code(), expected_json);
        let state = harness.wallpaper.search_family().get(&query.key()).unwrap();
        assert_eq!(state.status, SearchStatus::Error);
        assert_eq!(state.error, Some(expected_enum));
        let raw = harness
            .app
            .store()
            .get(&format!("{SEARCH_FAMILY}{}", query.key()))
            .unwrap()
            .value;
        assert_eq!(raw["error"], json!(expected_json));
    }
}
