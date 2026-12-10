use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

use super::search_entities as entities;
pub use super::search_tracks::set_video_base;
use super::search_tracks::synth_track;

const TOTAL_RESULTS: usize = 2040;
const PAGE_SIZE: usize = 40;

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
    if let Ok(layout) = std::env::var("SCD_PREVIEW_SEARCH_LAYOUT")
        && !layout.trim().is_empty()
    {
        out.push(("library.search_prefs", json!({ "layout": layout.trim() })));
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
