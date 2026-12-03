use std::sync::OnceLock;

use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

use super::library::genre_for;
use super::search_entities as entities;

static VIDEO_BASE: OnceLock<String> = OnceLock::new();

pub fn set_video_base(base: String) {
    let _ = VIDEO_BASE.set(base);
}

const TOTAL_RESULTS: usize = 2040;
const PAGE_SIZE: usize = 40;

const ADJ: [&str; 16] = [
    "Midnight", "Neon", "Velvet", "Analog", "Silver", "Distant", "Hollow", "Amber", "Static",
    "Solar", "Quiet", "Drifting", "Glass", "Warm", "Fading", "Deep",
];

const NOUN: [&str; 16] = [
    "Boulevard",
    "Horizon",
    "Pulse",
    "Transit",
    "Echo",
    "Signal",
    "Mirror",
    "Harbor",
    "Corridor",
    "Skyline",
    "Circuit",
    "Tide",
    "Memory",
    "Current",
    "Cascade",
    "Drift",
];

const ARTISTS: [&str; 12] = [
    "Nightshift",
    "Kairo",
    "Mono Harbor",
    "Northwave",
    "Lumen",
    "Tape Deck",
    "Vesper",
    "Cloudline",
    "Sable",
    "Arcadia",
    "Solis",
    "Halcyon",
];

const SYNTH_LINES: [&str; 6] = [
    "neon signs humming along the midnight avenue",
    "static rain drifting over silver skyline glass",
    "analog pulse fading through the empty harbor",
    "distant amber headlights on a quiet boulevard",
    "warm tape hiss echoing across the dark corridor",
    "velvet tide rolling under a fading solar horizon",
];

pub fn seed_rpcs() -> Vec<(&'static str, Value)> {
    let mut out: Vec<(&'static str, Value)> =
        ["ambient rain", "kavinsky", "late night", "synthwave"]
            .into_iter()
            .map(|q| ("library.search_remember", json!({ "q": q })))
            .collect();
    if let Ok(q) = std::env::var("SCD_PREVIEW_SEARCH_QUERY")
        && !q.trim().is_empty()
    {
        out.push((
            "library.type",
            json!({ "box": "search", "text": q.trim(), "now": true }),
        ));
    }
    if let Ok(view) = std::env::var("SCD_PREVIEW_SEARCH_VIEW")
        && !view.trim().is_empty()
    {
        out.push(("library.search_prefs", json!({ "view": view.trim() })));
    }
    out
}

pub fn answer_search(hit: &Hit, all: &[Value]) -> Option<Reply> {
    let (path, qs) = hit.path.split_once('?').unwrap_or((&hit.path, ""));
    let query = param(qs, "q").unwrap_or_default().to_ascii_lowercase();
    let page = param(qs, "page")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    let body = match path {
        "/search/db/tracks" => catalog_tracks_json(&query, page, all),
        "/search/lyrics" => lyrics_json(&query, page, all),
        "/search/db/artists" => entities::artists_json(all),
        "/search/db/users" | "/users" => entities::users_json(all),
        "/search/db/playlists" | "/playlists" => entities::playlists_json(all),
        "/search/db/albums" => entities::albums_json(all),
        "/tracks" => soundcloud_tracks_json(&query, page, all),
        "/search/vibe" => vibe_json(all),
        "/resolve" => {
            if qs.contains("404") || qs.contains("gone") {
                return Some(Reply::json(404, "{}"));
            }
            json!({ "urn": "soundcloud:tracks:101" }).to_string()
        }
        p if p.starts_with("/albums/") => entities::album_detail_json(p, all),
        _ => return None,
    };
    Some(Reply::json(200, &body))
}

fn param(qs: &str, key: &str) -> Option<String> {
    qs.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        if k == key {
            Some(decode_query(v))
        } else {
            None
        }
    })
}

fn decode_query(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(h), Some(l)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                    out.push((h << 4) | l);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn synth_track(idx: usize, all: &[Value], id_base: u64) -> Value {
    if idx < all.len() {
        let mut tr = all[idx].clone();
        if idx != 0 && idx != 3 {
            let id = id_base + idx as u64;
            if let Some(obj) = tr.as_object_mut() {
                obj.insert("id".into(), json!(id));
                obj.insert("urn".into(), json!(format!("soundcloud:tracks:{id}")));
            }
        }
        if (idx == 0 || idx == 1)
            && let Some(base) = VIDEO_BASE.get()
            && let Some(obj) = tr.as_object_mut()
        {
            let file = if idx == 0 {
                "nightcall-clip.mp4"
            } else {
                "acid-rain-clip.mp4"
            };
            obj.insert(
                "videos".into(),
                json!([{ "kind": "loop", "url": format!("{base}/video/{file}"), "offsetMs": 0, "loop": true }]),
            );
            obj.insert(
                "highlight".into(),
                json!({ "startMs": 32_000, "lengthMs": 15_000 }),
            );
        }
        return tr;
    }
    let tpl = &all[idx % all.len().max(1)];
    let id = id_base + idx as u64;
    let a = ADJ[idx % ADJ.len()];
    let n = NOUN[(idx / ADJ.len()) % NOUN.len()];
    let artist = ARTISTS[idx % ARTISTS.len()];
    let num = (idx / (ADJ.len() * NOUN.len())) + 1;
    let plays = 24_000 + ((idx as u64 * 7919) % 4_200_000);
    let duration = 162_000 + ((idx as u64 * 1733) % 185_000);
    let uid = 700 + (idx % ARTISTS.len());
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": format!("{artist} - {a} {n} {num:02}"),
        "genre": genre_for(idx),
        "duration": duration,
        "playback_count": plays,
        "likes_count": plays / 18 + 90,
        "reposts_count": plays / 90 + 12,
        "created_at": "2026-10-15T12:00:00Z",
        "artwork_url": tpl["artwork_url"],
        "waveform_url": tpl["waveform_url"],
        "user": {
            "id": uid,
            "urn": format!("soundcloud:users:{uid}"),
            "username": artist,
            "avatar_url": tpl["artwork_url"],
        }
    })
}

fn catalog_tracks_json(query: &str, page: usize, all: &[Value]) -> String {
    if query == "empty" || query.starts_with("zzz") {
        return json!({ "collection": [], "has_more": false }).to_string();
    }
    if query == "synthwave" || query == "2000" || query == "mega" {
        let (start, end, has_more) = match page {
            0 => (0, 2000, true),
            1 => (2000, TOTAL_RESULTS, false),
            _ => (TOTAL_RESULTS, TOTAL_RESULTS, false),
        };
        let items: Vec<Value> = (start..end).map(|i| synth_track(i, all, 20_000)).collect();
        return json!({ "collection": items, "has_more": has_more }).to_string();
    }
    let start = page.saturating_mul(PAGE_SIZE).min(TOTAL_RESULTS);
    let end = (start + PAGE_SIZE).min(TOTAL_RESULTS);
    let items: Vec<Value> = (start..end).map(|i| synth_track(i, all, 20_000)).collect();
    json!({ "collection": items, "has_more": end < TOTAL_RESULTS }).to_string()
}

fn soundcloud_tracks_json(query: &str, page: usize, all: &[Value]) -> String {
    if query == "empty" || query.starts_with("zzz") {
        return json!({ "collection": [], "has_more": false }).to_string();
    }
    let total = 200usize;
    let start = page.saturating_mul(PAGE_SIZE).min(total);
    let end = (start + PAGE_SIZE).min(total);
    let items: Vec<Value> = (start..end)
        .map(|i| synth_track((i + 5) % TOTAL_RESULTS, all, 30_000))
        .collect();
    json!({ "collection": items, "has_more": end < total }).to_string()
}

fn lyrics_json(query: &str, page: usize, all: &[Value]) -> String {
    if query == "empty" || query.starts_with("zzz") {
        return json!({ "collection": [], "has_more": false }).to_string();
    }
    let range = match page {
        0 => 0..4,
        1 => 4..6,
        _ => 6..6,
    };
    let hits: Vec<Value> = range
        .map(|i| {
            let tr = synth_track((i * 3 + 1) % all.len().max(1), all, 40_000);
            json!({
                "track": tr,
                "matchedLine": SYNTH_LINES[i % SYNTH_LINES.len()],
                "score": 0.94 - (i as f64) * 0.03,
            })
        })
        .collect();
    json!({ "collection": hits, "has_more": page == 0 }).to_string()
}

fn vibe_json(all: &[Value]) -> String {
    let items: Vec<Value> = (0..24)
        .map(|i| synth_track((i * 2) % all.len().max(1), all, 50_000))
        .collect();
    json!({
        "items": items,
        "atmosphere": { "topGenres": ["synthwave", "electronic", "lofi", "ambient"] },
        "status": "ready",
    })
    .to_string()
}
