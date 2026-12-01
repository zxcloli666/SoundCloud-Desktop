use std::path::PathBuf;

use sc_model::Track;
use scd_settings::{DesktopSettings, ObsTheme};
use serde_json::json;

use crate::follow::{info_of, prefs_of};

fn track(extra: serde_json::Value) -> Track {
    let mut base = json!({
        "id": 1,
        "urn": "soundcloud:tracks:1",
        "title": "Midnight City",
        "duration": 243_000,
        "permalink_url": "https://soundcloud.com/m83/midnight-city?utm=1",
        "artwork_url": "https://i1.sndcdn.com/artworks-x-large.jpg",
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "m83" },
    });
    base.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    serde_json::from_value(base).unwrap()
}

fn settings(edit: impl FnOnce(&mut DesktopSettings)) -> DesktopSettings {
    let mut settings = DesktopSettings::default();
    edit(&mut settings);
    settings
}

#[test]
fn the_server_needs_the_master_switch_the_server_switch_and_a_real_port() {
    let on = |enabled, server| {
        prefs_of(&settings(|s| {
            s.obs_enabled = enabled;
            s.obs_server = server;
        }))
        .server
    };
    assert!(on(true, true));
    assert!(!on(false, true));
    assert!(!on(true, false));
    assert!(
        !prefs_of(&settings(|s| {
            s.obs_enabled = true;
            s.obs_port = 80;
        }))
        .server
    );
}

#[test]
fn the_file_needs_the_master_switch_the_file_switch_and_a_path() {
    let path = |enabled, txt, text: &str| {
        prefs_of(&settings(|s| {
            s.obs_enabled = enabled;
            s.obs_txt = txt;
            s.obs_txt_path = text.to_owned();
        }))
        .txt
    };
    assert_eq!(
        path(true, true, " /tmp/now.txt "),
        Some(PathBuf::from("/tmp/now.txt"))
    );
    assert_eq!(path(false, true, "/tmp/now.txt"), None);
    assert_eq!(path(true, false, "/tmp/now.txt"), None);
    assert_eq!(path(true, true, "  "), None);
}

#[test]
fn look_settings_are_carried_over() {
    let prefs = prefs_of(&settings(|s| {
        s.obs_theme = ObsTheme::Vinyl;
        s.obs_progress = false;
        s.obs_hide_paused = true;
        s.obs_template = "{title}".to_owned();
        s.obs_port = 50_000;
    }));
    assert_eq!(prefs.theme, ObsTheme::Vinyl);
    assert!(!prefs.progress);
    assert!(prefs.hide_paused);
    assert_eq!(prefs.template, "{title}");
    assert_eq!(prefs.port, 50_000);
}

#[test]
fn a_track_becomes_title_artist_link_and_big_artwork() {
    let info = info_of(&track(json!({})));
    assert_eq!(info.title, "Midnight City");
    assert_eq!(info.artist, "m83");
    assert_eq!(
        info.url.as_deref(),
        Some("https://soundcloud.com/m83/midnight-city")
    );
    assert_eq!(
        info.artwork.as_deref(),
        Some("https://i1.sndcdn.com/artworks-x-t500x500.jpg")
    );
    assert_eq!(info.duration_ms, 243_000);
}

#[test]
fn artwork_falls_back_to_the_avatar_and_local_tracks_have_no_link_or_cover() {
    let avatar = info_of(&track(json!({
        "artwork_url": null,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "m83", "avatar_url": "https://i1.sndcdn.com/avatars-x-large.jpg" },
    })));
    assert_eq!(
        avatar.artwork.as_deref(),
        Some("https://i1.sndcdn.com/avatars-x-t500x500.jpg")
    );
    let bare = info_of(&track(json!({ "artwork_url": null })));
    assert_eq!(bare.artwork, None);
    let local = info_of(&track(
        json!({ "urn": "local:tracks:abc", "artwork_url": "file:///x.png" }),
    ));
    assert_eq!(local.url, None);
    assert_eq!(local.artwork, None);
}
