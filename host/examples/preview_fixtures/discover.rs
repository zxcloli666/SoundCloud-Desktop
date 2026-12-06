use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

use super::discover_moments::{ADJ, ARTISTS, GENRES, NOUN, moments_wave_json, param};
pub use super::discover_moments::{extra_related_tracks, set_video_base};

const ALBUM_KINDS: [&str; 4] = ["album", "ep", "single", "compilation"];

pub fn answer_discover(hit: &Hit, all: &[Value]) -> Option<Reply> {
    let path = hit.path.split('?').next().unwrap_or("");
    let qs = hit.path.split_once('?').map_or("", |(_, q)| q);
    match path {
        "/featured" => Some(Reply::json(200, &featured_json(all))),
        "/discover/summary" => Some(Reply::json(
            200,
            &json!({
                "artists_count": 14_820,
                "albums_count": 42_310,
                "fresh_count": 318,
                "fresh_window_days": 14,
            })
            .to_string(),
        )),
        "/discover/spotlight" => Some(Reply::json(200, &spotlight_json(all))),
        "/discover/tags" => Some(Reply::json(200, &tags_json())),
        "/discover/albums/by-year" => Some(Reply::json(200, &albums_by_year_json(qs, all))),
        "/discover/albums" => Some(albums_page_reply(qs, all)),
        "/discover/artists" => Some(artists_page_reply(qs, all)),
        "/discover/random" => {
            let kind = param(qs, "type").unwrap_or("album");
            let id = if kind == "artist" { "11" } else { "al-2026-0" };
            Some(Reply::json(200, &json!({ "id": id }).to_string()))
        }
        "/recommendations/wave"
            if param(qs, "mode") == Some("moments") || param(qs, "moments") == Some("1") =>
        {
            Some(Reply::json(200, &moments_wave_json(qs, all)))
        }
        "/recommendations/wave/feedback" => {
            Some(Reply::json(200, &json!({ "cursor": "" }).to_string()))
        }
        "/recommendations/feedback" | "/events" => Some(Reply::json(200, r#"{"ok":true}"#)),
        _ => None,
    }
}

fn featured_json(all: &[Value]) -> String {
    let first = all.first().cloned().unwrap_or_else(|| json!({}));
    json!({ "type": "track", "data": first }).to_string()
}

fn album_card_json(idx: usize, year: i32, kind: &str, all: &[Value]) -> Value {
    let artist = ARTISTS[idx % ARTISTS.len()];
    let tpl = &all[idx % all.len().max(1)];
    let title = format!("{} {}", ADJ[idx % ADJ.len()], NOUN[(idx / 2) % NOUN.len()]);
    json!({
        "id": format!("al-{year}-{idx}"),
        "title": title,
        "type": kind,
        "release_year": year,
        "release_month": 1 + (idx % 12),
        "cover_url": tpl["artwork_url"],
        "confidence": 0.92,
        "primary_artist": {
            "id": artist.0,
            "name": artist.1,
            "avatar_url": tpl["artwork_url"],
        },
        "track_count": 6 + (idx % 9),
        "total_duration_ms": (6 + (idx % 9)) as u64 * 215_000,
        "popularity": 0.58 + ((idx % 40) as f64) * 0.01,
        "star": idx.is_multiple_of(3),
    })
}

fn artist_card_json(idx: usize, all: &[Value]) -> Value {
    let base = ARTISTS[idx % ARTISTS.len()];
    let tpl = &all[idx % all.len().max(1)];
    let suffix = if idx < ARTISTS.len() {
        String::new()
    } else {
        format!(" {}", idx / ARTISTS.len() + 1)
    };
    let g1 = GENRES[idx % GENRES.len()].to_lowercase();
    let g2 = GENRES[(idx + 2) % GENRES.len()].to_lowercase();
    json!({
        "id": format!("ar-{idx}"),
        "name": format!("{}{}", base.1, suffix),
        "country": base.2,
        "avatar_url": tpl["artwork_url"],
        "confidence": if idx.is_multiple_of(5) { 0.55 } else { 0.91 },
        "track_count_primary": 18 + (idx % 45),
        "track_count_featured": idx % 9,
        "album_count": 2 + (idx % 8),
        "monthly_listeners": 85_000 + (idx as u64) * 14_300,
        "trending": 0.3 + ((idx % 60) as f64) * 0.01,
        "popularity": 0.42 + ((idx % 55) as f64) * 0.01,
        "tags": [g1, g2],
        "star": idx.is_multiple_of(2),
        "aura_id": if idx.is_multiple_of(2) { json!(base.3) } else { Value::Null },
        "custom_hex": Value::Null,
    })
}

fn spotlight_json(all: &[Value]) -> String {
    let mut items = Vec::new();
    for i in 0..8 {
        if i % 2 == 0 {
            items.push(json!({
                "kind": "album",
                "album": album_card_json(i, 2026, ALBUM_KINDS[i % 2], all),
            }));
        } else {
            let mut ar = artist_card_json(i, all);
            if let Some(map) = ar.as_object_mut() {
                map.insert("star".into(), json!(true));
                map.insert("aura_id".into(), json!(ARTISTS[i % ARTISTS.len()].3));
            }
            items.push(json!({
                "kind": "artist",
                "artist": ar,
            }));
        }
    }
    json!({ "items": items }).to_string()
}

fn tags_json() -> String {
    let items: Vec<Value> = GENRES
        .iter()
        .enumerate()
        .map(|(i, label)| {
            json!({
                "id": label.to_lowercase(),
                "label": label,
                "count": 2_400 - i * 240,
            })
        })
        .collect();
    json!({ "items": items, "next_cursor": Value::Null }).to_string()
}

fn albums_by_year_json(qs: &str, all: &[Value]) -> String {
    let wanted_kind = param(qs, "kind");
    let years = [2026, 2025, 2024, 2023];
    let buckets: Vec<Value> = years
        .iter()
        .enumerate()
        .map(|(yi, &year)| {
            let items: Vec<Value> = (0..12)
                .map(|i| {
                    let idx = yi * 12 + i;
                    let kind = wanted_kind.unwrap_or(ALBUM_KINDS[idx % ALBUM_KINDS.len()]);
                    album_card_json(idx, year, kind, all)
                })
                .collect();
            json!({ "year": year, "items": items })
        })
        .collect();
    json!({ "buckets": buckets }).to_string()
}

fn albums_page_reply(qs: &str, all: &[Value]) -> Reply {
    if param(qs, "q") == Some("error") {
        return Reply::json(502, r#"{"error":"upstream"}"#);
    }
    let page = param(qs, "cursor")
        .and_then(|c| c.strip_prefix('p'))
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(0);
    let q = param(qs, "q").map(|s| s.to_lowercase());
    let kind = param(qs, "kind");
    let mut all_items: Vec<Value> = (0..160)
        .map(|i| {
            album_card_json(
                i,
                2026 - (i % 4) as i32,
                ALBUM_KINDS[i % ALBUM_KINDS.len()],
                all,
            )
        })
        .filter(|a| kind.is_none_or(|k| a["type"].as_str() == Some(k)))
        .filter(|a| {
            q.as_deref().is_none_or(|needle| {
                a["title"]
                    .as_str()
                    .unwrap_or_default()
                    .to_lowercase()
                    .contains(needle)
                    || a["primary_artist"]["name"]
                        .as_str()
                        .unwrap_or_default()
                        .to_lowercase()
                        .contains(needle)
            })
        })
        .collect();
    let start = page * 80;
    let slice: Vec<Value> = if start < all_items.len() {
        let end = (start + 80).min(all_items.len());
        all_items.drain(start..end).collect()
    } else {
        Vec::new()
    };
    let next_cursor =
        (start + 80 < 160 && !slice.is_empty() && q.is_none()).then(|| format!("p{}", page + 1));
    Reply::json(
        200,
        &json!({ "items": slice, "next_cursor": next_cursor }).to_string(),
    )
}

fn artists_page_reply(qs: &str, all: &[Value]) -> Reply {
    if param(qs, "q") == Some("error") {
        return Reply::json(502, r#"{"error":"upstream"}"#);
    }
    let page = param(qs, "cursor")
        .and_then(|c| c.strip_prefix('p'))
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(0);
    let q = param(qs, "q").map(|s| s.to_lowercase());
    let tag = param(qs, "tag").map(|s| s.to_lowercase());
    let mut all_items: Vec<Value> = (0..160)
        .map(|i| artist_card_json(i, all))
        .filter(|a| {
            tag.as_deref().is_none_or(|want| {
                a["tags"]
                    .as_array()
                    .is_some_and(|arr| arr.iter().any(|t| t.as_str() == Some(want)))
            })
        })
        .filter(|a| {
            q.as_deref().is_none_or(|needle| {
                a["name"]
                    .as_str()
                    .unwrap_or_default()
                    .to_lowercase()
                    .contains(needle)
            })
        })
        .collect();
    let start = page * 80;
    let slice: Vec<Value> = if start < all_items.len() {
        let end = (start + 80).min(all_items.len());
        all_items.drain(start..end).collect()
    } else {
        Vec::new()
    };
    let next_cursor =
        (start + 80 < 160 && !slice.is_empty() && q.is_none()).then(|| format!("p{}", page + 1));
    Reply::json(
        200,
        &json!({ "items": slice, "next_cursor": next_cursor }).to_string(),
    )
}
