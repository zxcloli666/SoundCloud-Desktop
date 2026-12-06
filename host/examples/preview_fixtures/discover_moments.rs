use std::sync::OnceLock;

use serde_json::{Value, json};

static VIDEO_BASE: OnceLock<String> = OnceLock::new();

pub fn set_video_base(base: String) {
    let _ = VIDEO_BASE.set(base);
}

fn video_url() -> Option<String> {
    VIDEO_BASE
        .get()
        .map(|base| format!("{base}/video/nightcall-clip.mp4"))
}

pub const GENRES: [&str; 7] = [
    "Synthwave",
    "Electronic",
    "Ambient",
    "House",
    "Downtempo",
    "Indie",
    "Lo-Fi",
];

pub const ADJ: [&str; 12] = [
    "Velvet", "Midnight", "Glass", "Static", "Solar", "Neon", "Quiet", "Drifting", "Analog",
    "Amber", "Silver", "Deep",
];

pub const NOUN: [&str; 12] = [
    "Horizon", "Signal", "Pulse", "Transit", "Echo", "Current", "Mirror", "Tide", "Memory",
    "Circuit", "Skyline", "Drift",
];

pub const ARTISTS: [(&str, &str, &str, &str); 10] = [
    ("11", "Kavinsky", "FR", "sunset"),
    ("12", "Lorn", "US", "abyss"),
    ("13", "Burial", "GB", "mist"),
    ("14", "HOME", "US", "ember"),
    ("15", "Clams Casino", "US", "mint"),
    ("21", "Kairo", "DE", "violet"),
    ("22", "Northwave", "SE", "cobalt"),
    ("23", "Vesper", "JP", "rose"),
    ("24", "Sable", "CA", "gold"),
    ("25", "Halcyon", "NL", "aqua"),
];

pub fn extra_related_tracks(all: &[Value]) -> Vec<Value> {
    let base_len = all.len().max(1);
    let mut out = Vec::with_capacity(49);
    for i in 0..49usize {
        let id = 50_000 + i as u64;
        let genre = GENRES[i % GENRES.len()];
        let tpl = &all[i % base_len];
        let artist = ARTISTS[i % ARTISTS.len()];
        let title = format!(
            "{} - {} {}",
            artist.1,
            ADJ[i % ADJ.len()],
            NOUN[(i / ADJ.len()) % NOUN.len()]
        );
        let mut obj = json!({
            "id": id,
            "urn": format!("soundcloud:tracks:{id}"),
            "title": title,
            "genre": genre,
            "duration": 182_000 + (i as u64) * 3_100,
            "playback_count": 480_000 + (i as u64) * 19_000,
            "likes_count": 12_400 + (i as u64) * 410,
            "artwork_url": tpl["artwork_url"],
            "waveform_url": tpl["waveform_url"],
            "highlight": { "startMs": 42_000 + (i as u64 % 5) * 8_000, "lengthMs": 30_000 },
            "user": {
                "id": artist.0.parse::<u64>().unwrap_or(11),
                "urn": format!("soundcloud:users:{}", artist.0),
                "username": artist.1,
                "avatar_url": tpl["artwork_url"],
            },
        });
        if i == 14
            && let Some(map) = obj.as_object_mut()
        {
            map.insert("access".into(), json!("preview"));
            map.insert("policy".into(), json!("SNIP"));
        }
        out.push(obj);
    }
    out
}

pub fn moments_wave_json(qs: &str, all: &[Value]) -> String {
    let page = param(qs, "cursor")
        .and_then(|c| c.strip_prefix('m'))
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(0);
    let limit = param(qs, "limit")
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(8)
        .clamp(1, 20);
    let total = 220usize;
    let start = page * limit;
    let end = (start + limit).min(total);
    let base_len = all.len().max(1);
    let vid = video_url();
    let mut tracks = Vec::with_capacity(end.saturating_sub(start));
    for i in start..end {
        let id = 60_000 + i as u64;
        let tpl = &all[i % base_len];
        let artist = ARTISTS[i % ARTISTS.len()];
        let title = format!(
            "{} - {} {} #{}",
            artist.1,
            ADJ[i % ADJ.len()],
            NOUN[(i / ADJ.len()) % NOUN.len()],
            i + 1
        );
        let mut obj = json!({
            "id": id,
            "urn": format!("soundcloud:tracks:{id}"),
            "title": title,
            "genre": GENRES[i % GENRES.len()],
            "duration": 195_000 + (i as u64 % 8) * 14_000,
            "playback_count": 210_000 + (i as u64) * 5_400,
            "likes_count": 4_200 + (i as u64) * 120,
            "artwork_url": tpl["artwork_url"],
            "waveform_url": tpl["waveform_url"],
            "highlight": {
                "startMs": 36_000 + (i as u64 % 6) * 9_000,
                "lengthMs": 30_000,
            },
            "user": {
                "id": artist.0.parse::<u64>().unwrap_or(11),
                "urn": format!("soundcloud:users:{}", artist.0),
                "username": artist.1,
                "avatar_url": tpl["artwork_url"],
            },
        });
        if let Some(url) = &vid
            && i.is_multiple_of(2)
            && let Some(map) = obj.as_object_mut()
        {
            map.insert(
                "videos".into(),
                json!([{ "kind": "loop", "url": url, "offsetMs": 0, "loop": true }]),
            );
        }
        let urn = format!("soundcloud:tracks:{id}");
        tracks.push(json!({ "id": id, "urn": urn, "track": obj }));
    }
    let cursor = if end < total {
        format!("m{}", page + 1)
    } else {
        String::new()
    };
    json!({ "tracks": tracks, "cursor": cursor }).to_string()
}

pub fn param<'a>(qs: &'a str, key: &str) -> Option<&'a str> {
    qs.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key && !v.is_empty()).then_some(v)
    })
}
