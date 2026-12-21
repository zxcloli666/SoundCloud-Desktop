mod common;
#[path = "export_ts_support/mod.rs"]
mod support;

use support::chat_methods::{CHAT_ROOM_SLICES, CHAT_THREAD_METHODS};
use support::gone::GONE;
use support::keys::{EVENTS, SLICES};
use support::methods::{FIRST, SECOND};
use support::offline::{OFFLINE_METHODS, OFFLINE_SLICES};
use support::page_methods::{
    CHAT_UI_METHODS, DISCOVER_METHODS, PEOPLE_METHODS, PLAYLIST_ALBUM_METHODS, SEARCH_METHODS,
    SETTINGS_METHODS, TRACK_METHODS,
};
use support::types::NAMED;

#[tokio::test]
async fn export_typescript() {
    let fixture = common::start().await;
    let ts = fixture.host.typescript();
    assert!(
        ts.contains("\"app.info\": { args: null, out: AppInfo };"),
        "{ts}"
    );
    for key in [
        FIRST,
        SECOND,
        SEARCH_METHODS,
        PLAYLIST_ALBUM_METHODS,
        TRACK_METHODS,
        SETTINGS_METHODS,
        PEOPLE_METHODS,
        DISCOVER_METHODS,
        CHAT_UI_METHODS,
        CHAT_THREAD_METHODS,
        CHAT_ROOM_SLICES,
        OFFLINE_METHODS,
        OFFLINE_SLICES,
        SLICES,
        EVENTS,
    ]
    .into_iter()
    .flatten()
    {
        assert!(ts.contains(&format!("\"{key}\": ")), "{key} missing");
    }
    for field in ["offline_bypass", "home_station"] {
        assert_eq!(
            ts.contains(&format!("{field}:")),
            field == "offline_bypass",
            "{field}"
        );
    }
    assert!(
        ts.contains("offline_bypass: boolean, offline: "),
        "api.hosts offline missing"
    );
    for gone in GONE {
        assert!(!ts.contains(&format!("\"{gone}\": ")), "{gone} is back");
    }
    let mut names = std::collections::HashSet::new();
    for line in ts.lines() {
        if let Some(rest) = line.strip_prefix("export type ") {
            let name = rest.split([' ', '<']).next().unwrap();
            assert!(names.insert(name.to_owned()), "{name} is declared twice");
        }
    }
    for name in NAMED {
        assert!(names.contains(*name), "{name} missing");
    }
    for name in [
        "PlayerOutput",
        "PlayerSink",
        "PlayerPreview",
        "PlayerPreviewEnded",
        "MiniPlayerStatus",
        "MiniPlayerMode",
        "MiniPlayerGameLook",
    ] {
        assert!(names.contains(name), "{name} missing");
    }
    for method in [
        "miniplayer.status",
        "miniplayer.open",
        "miniplayer.close",
        "miniplayer.toggle",
        "miniplayer.set_mode",
        "miniplayer.toggle_mode",
        "miniplayer.set_click_through",
        "miniplayer.toggle_click_through",
    ] {
        assert!(ts.contains(&format!("\"{method}\": ")), "{method} missing");
    }
    if let Ok(dir) = std::env::var("SC_TS_OUT") {
        let path = fixture.host.write_typescript(dir.as_ref()).unwrap();
        println!("wrote {}", path.display());
    }
}
