use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

pub use super::import_seed::{dialogs_config, seed_import_profile};

static MATCH_COUNTER: AtomicUsize = AtomicUsize::new(0);
static SYNC_STEP: AtomicUsize = AtomicUsize::new(0);

const COVERS: [&str; 5] = [
    "https://i1.sndcdn.com/artworks-nightcall-t200x200.png",
    "https://i1.sndcdn.com/artworks-acid-rain-t200x200.png",
    "https://i1.sndcdn.com/artworks-archangel-t200x200.png",
    "https://i1.sndcdn.com/artworks-resonance-t200x200.png",
    "https://i1.sndcdn.com/artworks-im-god-t200x200.png",
];

const ADJ: [&str; 12] = [
    "Midnight", "Velvet", "Solar", "Neon", "Silver", "Analog", "Distant", "Amber", "Static",
    "Drifting", "Glass", "Hollow",
];

const NOUN: [&str; 12] = [
    "Horizon", "Signal", "Pulse", "Transit", "Echo", "Mirror", "Harbor", "Skyline", "Circuit",
    "Tide", "Memory", "Cascade",
];

const ARTISTS: [&str; 10] = [
    "Kavinsky",
    "Lorn",
    "Burial",
    "HOME",
    "Clams Casino",
    "Nightshift",
    "Kairo",
    "Northwave",
    "Vesper",
    "Halcyon",
];

pub fn answer_sync() -> Reply {
    let state = if std::env::var("SCD_PREVIEW_SYNC_CYCLE").ok().as_deref() == Some("1") {
        match SYNC_STEP.fetch_add(1, Ordering::Relaxed) % 4 {
            0 => "syncing",
            1 => "delayed",
            2 => "dead",
            _ => "synced",
        }
    } else {
        match std::env::var("SCD_PREVIEW_SYNC_STATE").ok().as_deref() {
            Some("delayed") => "delayed",
            Some("dead") => "dead",
            Some("synced") => "synced",
            Some("relogin") => "relogin",
            _ => "syncing",
        }
    };
    let body = match state {
        "delayed" => json!({
            "pendingCount": 2,
            "failedCount": 0,
            "delayedCount": 3,
            "deadCount": 0,
            "needsRelogin": false
        }),
        "dead" => json!({
            "pendingCount": 0,
            "failedCount": 2,
            "delayedCount": 0,
            "deadCount": 2,
            "needsRelogin": false
        }),
        "relogin" => json!({
            "pendingCount": 0,
            "failedCount": 1,
            "delayedCount": 0,
            "deadCount": 0,
            "needsRelogin": true
        }),
        "synced" => json!({
            "pendingCount": 0,
            "failedCount": 0,
            "delayedCount": 0,
            "deadCount": 0,
            "needsRelogin": false
        }),
        _ => json!({
            "pendingCount": 4,
            "failedCount": 0,
            "delayedCount": 0,
            "deadCount": 0,
            "needsRelogin": false
        }),
    };
    Reply::json(200, &body.to_string())
}

pub fn answer_import(hit: &Hit) -> Option<Reply> {
    let (path, qs) = hit.path.split_once('?').unwrap_or((&hit.path, ""));
    if hit.method == "POST" && path == "/me/sync/retry" {
        return Some(Reply::json(200, r#"{"ok":true}"#));
    }
    if hit.method == "POST" && path == "/tracks/match" {
        return Some(match_tracks_reply(&hit.body));
    }
    if hit.method == "GET" && path == "/tracks" && qs.contains("ids=") {
        return Some(tracks_by_ids_reply(qs));
    }
    if hit.method == "POST" && path == "/playlists" {
        let req: Value = serde_json::from_str(&hit.body).unwrap_or(Value::Null);
        let title = req["playlist"]["title"]
            .as_str()
            .unwrap_or("Imported Playlist")
            .to_owned();
        let count = req["playlist"]["tracks"]
            .as_array()
            .map(Vec::len)
            .unwrap_or(0);
        return Some(Reply::json(
            200,
            &json!({
                "id": 8801,
                "urn": "soundcloud:playlists:8801",
                "title": title,
                "track_count": count,
                "permalink_url": "https://soundcloud.com/loli/sets/imported-playlist",
                "artwork_url": COVERS[0]
            })
            .to_string(),
        ));
    }
    if hit.method == "PUT" && path.starts_with("/playlists/") {
        return Some(Reply::json(200, r#"{"ok":true}"#));
    }
    if hit.method == "POST" && path == "/tracks/upload" {
        let mut reply = Reply::json(
            200,
            &json!({
                "id": 9901,
                "urn": "soundcloud:tracks:9901",
                "title": "Midnight Demo",
                "permalink_url": "https://soundcloud.com/loli/midnight-demo",
                "artwork_url": COVERS[3]
            })
            .to_string(),
        );
        let delay_ms = std::env::var("SCD_PREVIEW_UPLOAD_DELAY_MS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(900);
        if delay_ms > 0 {
            reply.delay = Duration::from_millis(delay_ms);
        }
        return Some(reply);
    }
    None
}

fn match_tracks_reply(body: &str) -> Reply {
    let parsed: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let items = parsed["items"].as_array().cloned().unwrap_or_default();
    let base = MATCH_COUNTER.fetch_add(items.len(), Ordering::Relaxed);
    let results: Vec<Value> = items
        .iter()
        .enumerate()
        .map(|(idx, _)| {
            let n = base + idx;
            if n % 7 == 3 {
                json!({ "urn": Value::Null })
            } else {
                let id = 20_000 + (n % 500);
                json!({ "urn": format!("soundcloud:tracks:{id}") })
            }
        })
        .collect();
    let mut reply = Reply::json(200, &json!({ "results": results }).to_string());
    if let Ok(ms) = std::env::var("SCD_PREVIEW_IMPORT_DELAY_MS")
        && let Ok(val) = ms.parse::<u64>()
        && val > 0
    {
        reply.delay = Duration::from_millis(val);
    }
    reply
}

fn tracks_by_ids_reply(qs: &str) -> Reply {
    let raw_ids = qs
        .split('&')
        .find_map(|p| p.strip_prefix("ids="))
        .unwrap_or("");
    let decoded = raw_ids.replace("%3A", ":").replace("%2C", ",");
    let collection: Vec<Value> = decoded
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|urn| {
            let num = urn
                .rsplit(':')
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(101);
            let idx = num.saturating_sub(20_000);
            let artist = ARTISTS[idx % ARTISTS.len()];
            let adj = ADJ[idx % ADJ.len()];
            let noun = NOUN[(idx / ADJ.len()) % NOUN.len()];
            let cover = COVERS[idx % COVERS.len()];
            json!({
                "id": num,
                "urn": urn,
                "title": format!("{adj} {noun} #{:03}", idx + 1),
                "duration": 185_000 + ((idx % 9) * 14_000),
                "artwork_url": cover,
                "waveform_url": "https://wave.sndcdn.com/nightcall.png",
                "user": {
                    "id": 700 + (idx % ARTISTS.len()),
                    "urn": format!("soundcloud:users:{}", 700 + (idx % ARTISTS.len())),
                    "username": artist,
                    "avatar_url": cover
                }
            })
        })
        .collect();
    Reply::json(200, &json!({ "collection": collection }).to_string())
}
