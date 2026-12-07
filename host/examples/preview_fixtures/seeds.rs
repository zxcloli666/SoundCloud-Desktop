use std::path::Path;
use std::time::Duration;

use sc_api::testing::Reply;
use serde_json::{Value, json};

use super::{home, media, track};

const BULK_COUNT: usize = 16;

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

pub fn seed_covers(images_dir: &Path) {
    for seed in &SEEDS {
        media::write_cover(images_dir, &cover_url(seed.slug), seed.palette);
    }
}

pub fn audio_reply(id: &str) -> Reply {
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

pub fn cover_url(slug: &str) -> String {
    format!("https://i1.sndcdn.com/artworks-{slug}-t200x200.png")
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

fn ascii_samples(duration_ms: u64) -> u32 {
    let mut n = ((duration_ms * 8) as u32) & 0x7F7F_7F7F;
    while !n.to_le_bytes().iter().all(|&b| b < 0x80)
        || !(n + 36).to_le_bytes().iter().all(|&b| b < 0x80)
    {
        n = n.saturating_add(1);
    }
    n
}
