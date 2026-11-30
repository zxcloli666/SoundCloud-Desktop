mod common;

use std::fs;

use sc_store::Store;
use scd_settings::{DesktopSettings, open};
use serde_json::{Value, json};
use std::time::Duration;

use common::app_in;

fn write_old(dir: &std::path::Path, version: u32, state: Value) -> std::path::PathBuf {
    let path = dir.join("sc-settings.json");
    let raw = serde_json::to_vec(&json!({"state": state, "version": version})).unwrap();
    fs::write(&path, raw).unwrap();
    path
}

fn store_in(dir: &std::path::Path) -> Store {
    Store::new(dir.join("state"), tokio::runtime::Handle::current())
        .with_throttle(Duration::from_millis(20))
}

#[tokio::test]
async fn imports_the_old_file_once_and_never_writes_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_old(
        dir.path(),
        27,
        json!({
            "scheme": "white",
            "accentColor": "#ABCDEF",
            "themePreset": "custom",
            "perfMode": "light",
            "perfModeUserSet": true,
            "backgroundImage": "wall.jpg",
            "backgroundOpacity": 0.9,
            "wallpaperRotationNames": ["a", 5, "b"],
            "uiScale": 115,
            "miniPlayerOpacity": 0.5,
            "trackColumns": {"plays": 70},
            "pinnedPlaylists": [
                {"urn": "p1", "title": "x", "artworkUrl": null},
                {"nope": 1},
                {"urn": "p1", "title": "dup", "artworkUrl": null}
            ],
            "startupPage": "somewhere",
            "interfaceFont": "rubik",
            "layouts": {
                "home": [{"id": "river", "hidden": false}, {"id": 4}],
                "deck": [{"id": "sound", "hidden": false, "zone": "bogus"}]
            },
            "globalHotkeys": {"playPause": "Alt+KeyP", "mute": "not-a-key"},
            "obsPort": 99,
            "obsTemplate": "{title}",
            "language": "ru",
            "autoplay": false
        }),
    );
    let before = fs::read(&path).unwrap();
    let store = store_in(dir.path());
    let doc = open(&store, Some(&path)).unwrap();
    let got = doc.get();
    assert_eq!(serde_json::to_value(got.scheme).unwrap(), "white");
    assert_eq!(got.accent_color, "#abcdef");
    assert!(got.perf_mode_user_set);
    assert_eq!(got.background_image, "wall.jpg");
    assert_eq!(got.background_opacity, 0.7);
    assert_eq!(got.wallpaper_rotation_names, ["a", "b"]);
    assert_eq!(got.ui_scale, 120);
    assert_eq!(got.mini_player_opacity, Some(0.5));
    assert_eq!(got.track_columns.plays, Some(70));
    assert_eq!(got.pinned_playlists.len(), 1);
    assert_eq!(got.pinned_playlists[0].title, "x");
    assert_eq!(serde_json::to_value(got.startup_page).unwrap(), "home");
    assert_eq!(serde_json::to_value(got.interface_font).unwrap(), "rubik");
    assert_eq!(got.layouts.home.len(), 1);
    assert_eq!(got.layouts.deck[0].zone, None);
    assert_eq!(got.global_hotkeys.play_pause, "Alt+KeyP");
    assert_eq!(got.global_hotkeys.mute, "");
    assert_eq!(got.global_hotkeys.next, "Control+Alt+ArrowRight");
    assert_eq!(got.obs_port, 48555);
    assert_eq!(got.obs_template, "{title}");
    doc.flush().await.unwrap();
    assert_eq!(fs::read(&path).unwrap(), before);

    fs::write(&path, b"garbage").unwrap();
    let again = open(&store_in(dir.path()), Some(&path)).unwrap();
    assert_eq!(again.get(), got);
}

#[tokio::test]
async fn old_migrations_reach_the_layouts() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_old(
        dir.path(),
        24,
        json!({"layouts": {"player": [
            {"id": "like", "hidden": false},
            {"id": "eq", "hidden": false, "zone": "after"},
            {"id": "queue", "hidden": false}
        ]}}),
    );
    let doc = open(&store_in(dir.path()), Some(&path)).unwrap();
    let got = doc.get();
    let ids: Vec<_> = got.layouts.player.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["like", "sound", "queue"]);
    let deck: Vec<_> = got.layouts.deck.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(deck, ["like", "sound", "queue"]);
}

#[tokio::test]
async fn missing_or_newer_old_file_gives_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("sc-settings.json");
    let doc = open(&store_in(dir.path()), Some(&missing)).unwrap();
    assert_eq!(doc.get(), DesktopSettings::default());

    let dir = tempfile::tempdir().unwrap();
    write_old(dir.path(), 99, json!({"uiScale": 120}));
    let (_app, handle) = app_in(dir.path());
    assert_eq!(handle.get(), DesktopSettings::default());
}

#[tokio::test]
async fn import_does_not_run_when_the_doc_exists() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (_app, handle) = app_in(dir.path());
        handle.doc().set(DesktopSettings::default());
        handle.flush().await.unwrap();
    }
    write_old(dir.path(), 27, json!({"uiScale": 130}));
    let (_app, handle) = app_in(dir.path());
    assert_eq!(handle.get().ui_scale, 100);
}
