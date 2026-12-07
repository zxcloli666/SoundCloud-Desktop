pub mod appearance;
pub mod chat;
mod chat_data;
mod chat_media;
mod chat_origin;
mod chat_origin_routes;
mod chat_payloads;
mod chat_room_data;
mod chat_storage;
mod chat_thread_conv1;
mod chat_thread_data;
mod chat_thread_embeds;
mod collection;
mod collection_album;
pub mod discover;
mod discover_moments;
mod home;
mod home_tracks;
pub mod import;
mod import_seed;
mod library;
pub mod login;
mod media;
pub mod news;
mod offline;
mod offline_local;
pub mod people;
mod people_data;
mod people_user;
pub mod queue;
pub mod search;
mod search_entities;
pub mod settings;
pub mod star;
mod star_data;
mod stats;
pub mod themes;
pub mod together;
mod together_data;
pub mod track;
mod track_data;
mod updater;
pub mod voice;
mod voice_settings;
mod voice_settings_data;
mod voice_states;

use std::fs;
use std::path::Path;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

pub const SESSION_TOKEN: &str = "preview-session-token";
pub const BULK_COUNT: usize = 16;

struct TrackSeed {
    id: u64,
    title: &'static str,
    user_id: u64,
    username: &'static str,
    duration_ms: u64,
    slug: &'static str,
    palette: ([u8; 3], [u8; 3], [u8; 3]),
}

const SEEDS: [TrackSeed; 5] = [
    TrackSeed {
        id: 101,
        title: "Kavinsky - Nightcall",
        user_id: 11,
        username: "Kavinsky",
        duration_ms: 258_000,
        slug: "nightcall",
        palette: ([255, 77, 121], [90, 45, 156], [11, 19, 50]),
    },
    TrackSeed {
        id: 102,
        title: "Lorn - Acid Rain",
        user_id: 12,
        username: "Lorn",
        duration_ms: 204_000,
        slug: "acid-rain",
        palette: ([0, 210, 255], [58, 71, 213], [19, 15, 46]),
    },
    TrackSeed {
        id: 103,
        title: "Burial - Archangel",
        user_id: 13,
        username: "Burial",
        duration_ms: 239_000,
        slug: "archangel",
        palette: ([44, 62, 80], [76, 161, 175], [28, 40, 51]),
    },
    TrackSeed {
        id: 104,
        title: "HOME - Resonance",
        user_id: 14,
        username: "HOME",
        duration_ms: 212_000,
        slug: "resonance",
        palette: ([255, 140, 56], [218, 56, 114], [24, 16, 48]),
    },
    TrackSeed {
        id: 105,
        title: "Clams Casino - I'm God",
        user_id: 15,
        username: "Clams Casino",
        duration_ms: 277_000,
        slug: "im-god",
        palette: ([98, 214, 168], [32, 108, 128], [12, 22, 34]),
    },
];

pub fn tracks() -> Vec<Value> {
    SEEDS.iter().map(track_json).collect()
}

pub fn bulk_entries() -> Vec<Value> {
    (0..BULK_COUNT)
        .map(|i| {
            json!({
                "urn": format!("soundcloud:tracks:{}", 900 + i),
                "durationMs": 180_000,
                "storageQuality": "hq",
                "quality": "hq",
            })
        })
        .collect()
}

pub fn seed_profile(root: &Path) {
    let settings = json!({ "state": { "language": "ru", "streamQuality": "hq" }, "version": 27 });
    let auth = json!({ "state": { "sessionId": SESSION_TOKEN }, "version": 0 });
    fs::write(root.join("sc-settings.json"), settings.to_string()).unwrap();
    if !login::logged_out() {
        fs::write(root.join("sc-auth.json"), auth.to_string()).unwrap();
    }
    login::seed_netcheck(root);
    let images_dir = root.join("images");
    for seed in &SEEDS {
        media::write_cover(&images_dir, &cover_url(seed.slug), seed.palette);
    }
    home::seed_extra_covers(&images_dir);
    offline::seed_profile(root, &tracks());
    import::seed_import_profile(root);
    appearance::seed_profile(root);
}

pub fn answer(hit: &Hit) -> Reply {
    if let Some(target) = hit.header("x-target") {
        if let Ok(raw) = BASE64.decode(target.as_bytes())
            && let Ok(url) = String::from_utf8(raw)
        {
            if url.contains("wave.sndcdn.com") && url.ends_with(".json") {
                return Reply::json(200, &media::waveform_json(&url));
            }
            if let Some(reply) = appearance::answer_relay(&url) {
                return reply;
            }
        }
        return Reply::json(502, "{}");
    }
    let path = hit.path.split('?').next().unwrap_or("");
    if path.starts_with("/x-target/") {
        return Reply::json(502, "{}");
    }
    if let Some(reply) = login::answer_login(hit) {
        return reply;
    }
    match path {
        "/me" => Reply::json(
            200,
            &json!({
                "id": 7,
                "urn": "soundcloud:users:7",
                "username": "loli",
                "full_name": "Loli",
                "avatar_url": cover_url("nightcall"),
                "public_favorites_count": 2000,
                "playlist_count": 4,
                "followings_count": 10,
            })
            .to_string(),
        ),
        "/me/subscription" => {
            if star::is_premium_mode() {
                Reply::json(200, r#"{"premium":true}"#)
            } else {
                Reply::json(200, r#"{"premium":false}"#)
            }
        }
        p if p.starts_with("/api/") => {
            star::answer_star(hit).unwrap_or_else(|| Reply::json(404, "{}"))
        }
        "/me/mobile" => Reply::json(
            200,
            &json!({
                "available": true,
                "linked": true,
                "status": "active",
                "plan": "high_tier",
                "planSeenAt": "2026-12-01T10:00:00Z",
                "uqOptIn": true,
            })
            .to_string(),
        ),
        "/me/sync" => import::answer_sync(),
        p if p.starts_with("/tracks/") && p.ends_with("/stream") => {
            let id = p.trim_start_matches("/tracks/").trim_end_matches("/stream");
            Reply::json(307, "").header("location", &format!("/audio/{id}"))
        }
        p if p.starts_with("/audio/") => {
            let id = p.trim_start_matches("/audio/");
            let bulk_num = id
                .rsplit([':', 'A'])
                .next()
                .and_then(|s| s.parse::<u64>().ok())
                .filter(|&n| (900..1000).contains(&n));
            let track_id = id
                .rsplit([':', 'A'])
                .next()
                .and_then(|s| s.parse::<u64>().ok());
            let samples = if track_id.is_some_and(|tid| (60_000..60_500).contains(&tid)) {
                ascii_samples(120_000)
            } else if bulk_num.is_some() || track_id.is_some_and(|tid| tid >= 10_000) {
                0x0000_2000
            } else if let Some(seed) = track_id.and_then(|tid| SEEDS.iter().find(|s| s.id == tid)) {
                ascii_samples(seed.duration_ms)
            } else if let Some(ms) = track_id.and_then(home::extra_duration) {
                ascii_samples(ms)
            } else {
                0x001F_7F00
            };
            let mut reply = Reply::json(200, &media::wav(samples)).header("x-audio-quality", "hq");
            if let Some(n) = bulk_num
                && n >= 905
            {
                reply.delay = Duration::from_secs(6);
            }
            reply
        }
        _ => chat::answer_chat(hit)
            .or_else(|| voice::answer_voice(hit))
            .or_else(|| together::answer_together(hit))
            .or_else(|| import::answer_import(hit))
            .or_else(|| home::answer_home(hit, &tracks()))
            .unwrap_or_else(|| Reply::json(200, "{}")),
    }
}

fn track_json(seed: &TrackSeed) -> Value {
    let mut obj = json!({
        "id": seed.id,
        "urn": format!("soundcloud:tracks:{}", seed.id),
        "title": seed.title,
        "duration": seed.duration_ms,
        "artwork_url": cover_url(seed.slug),
        "waveform_url": format!("https://wave.sndcdn.com/{}.png", seed.slug),
        "permalink_url": format!("https://soundcloud.com/preview/{}", seed.slug),
        "user": {
            "id": seed.user_id,
            "urn": format!("soundcloud:users:{}", seed.user_id),
            "username": seed.username,
        },
    });
    if seed.id == 101
        && let Some(map) = obj.as_object_mut()
    {
        map.insert("playback_count".into(), json!(1_420_800));
        map.insert("favoritings_count".into(), json!(2_140));
        map.insert("likes_count".into(), json!(2_140));
        map.insert("reposts_count".into(), json!(418));
        if let Some(url) = track::nightcall_video_url() {
            map.insert(
                "videos".into(),
                json!([{ "kind": "loop", "url": url, "offsetMs": 0, "loop": true }]),
            );
        }
    }
    obj
}

fn cover_url(slug: &str) -> String {
    format!("https://i1.sndcdn.com/artworks-{slug}-t200x200.png")
}

fn ascii_samples(duration_ms: u64) -> u32 {
    let mut n = ((duration_ms * 8) as u32) & 0x7F7F_7F7F;
    while !n.to_le_bytes().iter().all(|&b| b < 0x80)
        || !(n + 36).to_le_bytes().iter().all(|&b| b < 0x80)
    {
        n = n.saturating_add(1);
    }
    n
}
