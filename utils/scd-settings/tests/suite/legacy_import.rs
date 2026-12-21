use crate::common;

use std::fs;
use std::time::Duration;

use sc_store::Store;
use scd_keychain::{ChatError, ChatResult, Vault, Zeroizing};
use scd_settings::{DesktopSettings, WALLHAVEN_API_KEY, open};
use serde_json::{Value, json};

use common::{app_in, keychain_in, keychain_with};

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
            "wallhavenApiKey": "  legacy-wh-key  ",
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
    let keychain = keychain_in(dir.path());
    let doc = open(&store, &keychain, Some(&path)).unwrap();
    let got = doc.get();
    assert_eq!(serde_json::to_value(got.scheme).unwrap(), "white");
    assert_eq!(got.accent_color, "#abcdef");
    assert!(got.perf_mode_user_set);
    assert_eq!(got.background_image, "wall.jpg");
    assert_eq!(got.background_opacity, 0.7);
    assert_eq!(got.wallpaper_rotation_names, ["a", "b"]);
    assert!(got.wallhaven_api_key_set);
    assert_eq!(
        keychain
            .get_secret(WALLHAVEN_API_KEY)
            .unwrap()
            .unwrap()
            .as_slice(),
        b"legacy-wh-key"
    );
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
    let saved = fs::read_to_string(dir.path().join("state").join("desktop-settings.json")).unwrap();
    assert!(!saved.contains("legacy-wh-key"));
    assert!(!saved.contains("\"wallhavenApiKey\""));

    fs::write(&path, b"garbage").unwrap();
    let again = open(&store_in(dir.path()), &keychain, Some(&path)).unwrap();
    assert_eq!(again.get(), got);
}

#[tokio::test]
async fn plain_wallhaven_key_in_v1_desktop_settings_moves_to_keychain_and_is_removed() {
    let dir = tempfile::tempdir().unwrap();
    let state_dir = dir.path().join("state");
    fs::create_dir_all(&state_dir).unwrap();
    let doc_path = state_dir.join("desktop-settings.json");
    let v1 = json!({
        "version": 1,
        "value": {
            "uiScale": 120,
            "wallhavenApiKey": "  plain-v1-secret  "
        }
    });
    fs::write(&doc_path, serde_json::to_vec(&v1).unwrap()).unwrap();

    let keychain = keychain_in(dir.path());
    let doc = open(&store_in(dir.path()), &keychain, None).unwrap();
    let got = doc.get();
    assert_eq!(got.ui_scale, 120);
    assert!(got.wallhaven_api_key_set);
    assert_eq!(
        keychain
            .get_secret(WALLHAVEN_API_KEY)
            .unwrap()
            .unwrap()
            .as_slice(),
        b"plain-v1-secret"
    );

    let migrated = fs::read_to_string(&doc_path).unwrap();
    assert!(!migrated.contains("plain-v1-secret"));
    assert!(!migrated.contains("\"wallhavenApiKey\""));
    assert!(
        migrated.contains("\"wallhaven_api_key_set\":true")
            || migrated.contains("\"wallhaven_api_key_set\": true")
    );
}

struct DeniedVault;

impl Vault for DeniedVault {
    fn load(&self, _name: &str) -> ChatResult<Option<Zeroizing<Vec<u8>>>> {
        Err(ChatError::KeychainDenied)
    }

    fn save(&self, _name: &str, _secret: &[u8]) -> ChatResult<()> {
        Err(ChatError::KeychainDenied)
    }

    fn delete(&self, _name: &str) -> ChatResult<()> {
        Err(ChatError::KeychainDenied)
    }
}

#[tokio::test]
async fn plain_v1_key_stays_in_file_if_keychain_move_fails_and_moves_next_start() {
    let dir = tempfile::tempdir().unwrap();
    let state_dir = dir.path().join("state");
    fs::create_dir_all(&state_dir).unwrap();
    let doc_path = state_dir.join("desktop-settings.json");
    let v1 = json!({
        "version": 1,
        "value": {
            "wallhavenApiKey": "retry-me"
        }
    });
    fs::write(&doc_path, serde_json::to_vec(&v1).unwrap()).unwrap();

    let denied = keychain_with(dir.path(), Box::new(DeniedVault));
    let doc = open(&store_in(dir.path()), &denied, None).unwrap();
    assert!(!doc.get().wallhaven_api_key_set);
    drop(doc);
    let still_plain = fs::read_to_string(&doc_path).unwrap();
    assert!(still_plain.contains("retry-me"));

    let working = keychain_in(dir.path());
    let doc = open(&store_in(dir.path()), &working, None).unwrap();
    assert!(doc.get().wallhaven_api_key_set);
    assert_eq!(
        working
            .get_secret(WALLHAVEN_API_KEY)
            .unwrap()
            .unwrap()
            .as_slice(),
        b"retry-me"
    );
    let cleaned = fs::read_to_string(&doc_path).unwrap();
    assert!(!cleaned.contains("retry-me"));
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
    let keychain = keychain_in(dir.path());
    let doc = open(&store_in(dir.path()), &keychain, Some(&path)).unwrap();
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
    let keychain = keychain_in(dir.path());
    let doc = open(&store_in(dir.path()), &keychain, Some(&missing)).unwrap();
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

#[tokio::test]
async fn v2_legacy_click_through_hotkey_migrates_without_overwriting_custom_or_conflicting() {
    let dir = tempfile::tempdir().unwrap();
    let state_dir = dir.path().join("state");
    fs::create_dir_all(&state_dir).unwrap();
    let doc_path = state_dir.join("desktop-settings.json");

    let v2_legacy = json!({
        "version": 2,
        "value": {
            "globalHotkeys": {
                "miniPlayerClickThrough": scd_hotkeys::LEGACY_MINI_PLAYER_CLICK_THROUGH
            }
        }
    });
    fs::write(&doc_path, serde_json::to_vec(&v2_legacy).unwrap()).unwrap();
    let keychain = keychain_in(dir.path());
    let doc = open(&store_in(dir.path()), &keychain, None).unwrap();
    assert_eq!(
        doc.get().global_hotkeys.mini_player_click_through,
        scd_hotkeys::DEFAULT_MINI_PLAYER_CLICK_THROUGH
    );

    let custom_dir = tempfile::tempdir().unwrap();
    let custom_state = custom_dir.path().join("state");
    fs::create_dir_all(&custom_state).unwrap();
    let v2_custom = json!({
        "version": 2,
        "value": {
            "globalHotkeys": {
                "miniPlayerClickThrough": "Control+Shift+KeyJ"
            }
        }
    });
    fs::write(
        custom_state.join("desktop-settings.json"),
        serde_json::to_vec(&v2_custom).unwrap(),
    )
    .unwrap();
    let custom_doc = open(
        &store_in(custom_dir.path()),
        &keychain_in(custom_dir.path()),
        None,
    )
    .unwrap();
    assert_eq!(
        custom_doc.get().global_hotkeys.mini_player_click_through,
        "Control+Shift+KeyJ"
    );

    let conflict_dir = tempfile::tempdir().unwrap();
    let conflict_state = conflict_dir.path().join("state");
    fs::create_dir_all(&conflict_state).unwrap();
    let v2_conflict = json!({
        "version": 2,
        "value": {
            "globalHotkeys": {
                "like": scd_hotkeys::DEFAULT_MINI_PLAYER_CLICK_THROUGH,
                "miniPlayerClickThrough": scd_hotkeys::LEGACY_MINI_PLAYER_CLICK_THROUGH
            }
        }
    });
    fs::write(
        conflict_state.join("desktop-settings.json"),
        serde_json::to_vec(&v2_conflict).unwrap(),
    )
    .unwrap();
    let conflict_doc = open(
        &store_in(conflict_dir.path()),
        &keychain_in(conflict_dir.path()),
        None,
    )
    .unwrap();
    assert_eq!(
        conflict_doc.get().global_hotkeys.mini_player_click_through,
        scd_hotkeys::LEGACY_MINI_PLAYER_CLICK_THROUGH
    );
}
