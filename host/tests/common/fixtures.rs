use std::path::{Path, PathBuf};
use std::sync::Arc;

use sc_api::testing::{Hit, Reply};
use serde_json::json;

pub const FAKE_TOKEN: &str = "fake-session-for-tests";
pub const USER: &str = r#"{"id":7,"urn":"soundcloud:users:7","username":"fixture"}"#;

pub const LYRICS: &str =
    r#"{"syncedLrc":"[00:00.00]la la la","plainText":null,"source":"lrclib","status":"found"}"#;

pub fn answer(hit: &Hit) -> Reply {
    match hit.path.split('?').next() {
        Some("/me") => Reply::json(200, USER),
        Some("/me/subscription") => Reply::json(200, r#"{"premium":false}"#),
        Some(path) if path.starts_with("/tracks/") && path.ends_with("/stream") => {
            Reply::json(307, "").header("location", "/audio/1")
        }
        Some("/audio/1") => Reply::json(200, &wav()).header("x-audio-quality", "hq"),
        Some(path) if path.starts_with("/lyrics/") && !path.ends_with("/own") => {
            Reply::json(200, LYRICS)
        }
        _ => Reply::json(200, "{}"),
    }
}

pub fn bases(base: &str) -> sc_cache::Bases {
    sc_cache::Bases {
        api: base.to_owned(),
        api_star: base.to_owned(),
        stream: base.to_owned(),
        stream_star: base.to_owned(),
        storage: base.to_owned(),
        storage_star: base.to_owned(),
    }
}

fn wav() -> String {
    let samples: u32 = 98_048;
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((36 + samples).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(8u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(samples.to_le_bytes());
    bytes.resize(bytes.len() + samples as usize, b'@');
    String::from_utf8(bytes).expect("an 8-bit wav of plain ascii bytes")
}

pub fn picking(answer: Vec<PathBuf>) -> scd_dialogs::DialogRunner {
    Arc::new(move |_| {
        let answer = answer.clone();
        Box::pin(async move { Ok(answer) })
    })
}

pub fn legacy_files(dir: &Path) {
    let settings = json!({
        "state": {
            "language": "ru",
            "crossfadeSec": 4,
            "accentColor": "#112233",
            "uiScale": 110
        },
        "version": 27
    });
    let auth = json!({ "state": { "sessionId": FAKE_TOKEN }, "version": 0 });
    let scrobble = json!({
        "lastfm": null,
        "listenbrainz": { "token": "fake-listenbrainz-token", "profile": { "name": "fixture" } }
    });
    std::fs::write(dir.join("sc-settings.json"), settings.to_string()).unwrap();
    std::fs::write(dir.join("sc-auth.json"), auth.to_string()).unwrap();
    std::fs::write(dir.join("scrobble_accounts.json"), scrobble.to_string()).unwrap();
}
