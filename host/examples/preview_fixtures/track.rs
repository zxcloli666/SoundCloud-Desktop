use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, OnceLock};

use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

use super::track_data::{
    COMMENT_BODIES, COMMENTERS, SYNTH_LYRICS, TOTAL_COMMENTS, cover, favoriters_json,
    hero_track_json, moments_json, similar_json,
};

const MAX_POSTED_COMMENTS: usize = 64;

static VIDEO_BASE: OnceLock<String> = OnceLock::new();
static POSTED: OnceLock<Mutex<Vec<Value>>> = OnceLock::new();
static NEXT_POSTED_ID: AtomicI64 = AtomicI64::new(900_000);

pub fn set_video_base(base: String) {
    let _ = VIDEO_BASE.set(base);
}

pub fn nightcall_video_url() -> Option<String> {
    VIDEO_BASE
        .get()
        .map(|b| format!("{b}/video/nightcall-clip.mp4"))
}

fn posted() -> &'static Mutex<Vec<Value>> {
    POSTED.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn answer_track(hit: &Hit, all: &[Value]) -> Option<Reply> {
    let (path, qs) = hit.path.split_once('?').unwrap_or((&hit.path, ""));
    let method = hit.method.as_str();

    if method == "GET" && path == "/tracks/reactions/values" {
        return Some(Reply::json(
            200,
            &json!([
                { "valueUrn": "sc:interactiontypevalue:1f525", "emoji": "\u{1F525}" },
                { "valueUrn": "sc:interactiontypevalue:1f44f", "emoji": "\u{1F44F}" },
                { "valueUrn": "sc:interactiontypevalue:1f97a", "emoji": "\u{1F97A}" }
            ])
            .to_string(),
        ));
    }

    if path.starts_with("/tracks/") && path.ends_with("/reactions") && method == "GET" {
        return Some(Reply::json(200, &moments_json()));
    }
    if path.starts_with("/tracks/") && path.contains("/reactions/") {
        return Some(Reply::json(200, "{}"));
    }

    if path.starts_with("/tracks/") && path.ends_with("/comments/likes") && method == "GET" {
        return Some(Reply::json(200, &comment_likes_json(qs)));
    }
    if path.starts_with("/comments/") && path.ends_with("/like") {
        return Some(Reply::json(200, "{}"));
    }
    if path.starts_with("/comments/") && method == "DELETE" {
        return Some(Reply::json(200, "{}"));
    }

    if path.starts_with("/tracks/") && path.ends_with("/comments") {
        if method == "POST" {
            return Some(post_comment(hit));
        }
        return Some(Reply::json(200, &comments_page_json(qs)));
    }

    if path.starts_with("/tracks/") && path.ends_with("/favoriters") && method == "GET" {
        return Some(Reply::json(200, &favoriters_json()));
    }
    if path.starts_with("/tracks/") && path.ends_with("/related") && method == "GET" {
        let mut items: Vec<Value> = all.iter().skip(1).take(8).cloned().collect();
        items.extend(super::discover::extra_related_tracks(all));
        return Some(Reply::json(
            200,
            &json!({ "collection": items }).to_string(),
        ));
    }
    if path.starts_with("/recommendations/similar/") && method == "GET" {
        return Some(Reply::json(200, &similar_json(all)));
    }
    if path == "/lyrics/candidates" && method == "GET" {
        return Some(Reply::json(
            200,
            &json!({
                "candidates": [
                    {
                        "lrclibId": 7001,
                        "artist": "Kavinsky",
                        "title": "Nightcall",
                        "album": "OutRun",
                        "durationSec": 258.0,
                        "syncedLrc": SYNTH_LYRICS,
                        "plainText": Value::Null
                    },
                    {
                        "lrclibId": 7002,
                        "artist": "Kavinsky",
                        "title": "Nightcall (Live Edit)",
                        "album": "Nightcall EP",
                        "durationSec": 261.0,
                        "syncedLrc": Value::Null,
                        "plainText": "Neon rain falls across the quiet glass\nDistant headlights trace the silver lane"
                    }
                ]
            })
            .to_string(),
        ));
    }
    if path.starts_with("/lyrics/")
        && (path.contains("tracks%3A101") || path.contains("tracks:101"))
        && method == "GET"
    {
        return Some(Reply::json(
            200,
            &json!({
                "status": "found",
                "source": "lrclib",
                "syncedLrc": SYNTH_LYRICS,
                "plainText": Value::Null,
                "language": "en"
            })
            .to_string(),
        ));
    }
    if path.starts_with("/me/playlists/with/") && method == "GET" {
        return Some(Reply::json(200, r#"{"playlists":[]}"#));
    }
    if method == "GET" && path.starts_with("/tracks/") && !path.ends_with("/stream") {
        let decoded = path
            .trim_start_matches("/tracks/")
            .replace("%3A", ":")
            .replace("%3a", ":");
        if decoded == "soundcloud:tracks:101" {
            return Some(Reply::json(
                200,
                &hero_track_json(all, false, nightcall_video_url()).to_string(),
            ));
        }
        if decoded == "soundcloud:tracks:106" {
            return Some(Reply::json(
                200,
                &hero_track_json(all, true, None).to_string(),
            ));
        }
        if decoded == "soundcloud:tracks:404" {
            return Some(Reply::json(500, r#"{"error":"upstream failed"}"#));
        }
        if let Some(found) = all.iter().find(|t| t["urn"].as_str() == Some(&decoded)) {
            return Some(Reply::json(200, &found.to_string()));
        }
    }
    if path.starts_with("/superlikes/") && (method == "POST" || method == "DELETE") {
        let used = if method == "POST" { 7 } else { 6 };
        return Some(Reply::json(
            200,
            &json!({ "used": used, "limit": Value::Null }).to_string(),
        ));
    }
    if path.starts_with("/tracks/") && (method == "PUT" || method == "DELETE") {
        return Some(Reply::json(200, "{}"));
    }
    None
}

fn post_comment(hit: &Hit) -> Reply {
    let v: Value = serde_json::from_str(&hit.body).unwrap_or_default();
    let text = v
        .pointer("/comment/body")
        .and_then(Value::as_str)
        .unwrap_or("New note");
    let ts = v
        .pointer("/comment/timestamp")
        .and_then(Value::as_u64)
        .filter(|&n| n > 0);
    let mut guard = posted().lock().unwrap();
    let next_id = NEXT_POSTED_ID.fetch_add(1, Ordering::Relaxed);
    let created = json!({
        "id": next_id,
        "urn": format!("soundcloud:comments:{next_id}"),
        "body": text,
        "created_at": "2026-12-03T15:00:00Z",
        "timestamp": ts,
        "track_id": 101,
        "user": {
            "id": 7,
            "urn": "soundcloud:users:7",
            "username": "loli",
            "avatar_url": cover("nightcall")
        }
    });
    guard.insert(0, created.clone());
    guard.truncate(MAX_POSTED_COMMENTS);
    Reply::json(200, &created.to_string())
}

fn comments_page_json(qs: &str) -> String {
    let page = query_num(qs, "page").unwrap_or(0);
    let limit = query_num(qs, "limit").unwrap_or(20);
    let full_first = std::env::var("SCD_PREVIEW_COMMENTS_2000").as_deref() == Ok("1");
    let effective_limit = if full_first && page == 0 && limit == 20 {
        TOTAL_COMMENTS
    } else {
        limit
    };
    let start = page.saturating_mul(effective_limit).min(TOTAL_COMMENTS);
    let end = (start + effective_limit).min(TOTAL_COMMENTS);
    let mut items = Vec::with_capacity(end - start + 4);
    if page == 0 {
        for c in posted().lock().unwrap().iter() {
            items.push(c.clone());
        }
    }
    for i in start..end {
        let (author, slug) = COMMENTERS[i % COMMENTERS.len()];
        let body = COMMENT_BODIES[i % COMMENT_BODIES.len()];
        let ts = if i % 4 == 0 {
            Some(((i as u64 * 13_000) % 245_000) + 5_000)
        } else {
            None
        };
        items.push(json!({
            "id": 50_000 + i as i64,
            "urn": format!("soundcloud:comments:{}", 50_000 + i),
            "body": format!("{body} (#{})", i + 1),
            "created_at": "2026-11-26T18:30:00Z",
            "timestamp": ts,
            "track_id": 101,
            "user": {
                "id": 300 + (i % COMMENTERS.len()),
                "urn": format!("soundcloud:users:{}", 300 + (i % COMMENTERS.len())),
                "username": author,
                "avatar_url": cover(slug)
            }
        }));
    }
    json!({
        "collection": items,
        "has_more": end < TOTAL_COMMENTS,
        "total": TOTAL_COMMENTS
    })
    .to_string()
}

fn comment_likes_json(qs: &str) -> String {
    let urns = qs
        .split('&')
        .find_map(|p| p.strip_prefix("comments="))
        .unwrap_or("");
    let items: Vec<Value> = urns
        .split(',')
        .filter(|u| !u.is_empty())
        .enumerate()
        .map(|(i, raw)| {
            let urn = raw.replace("%3A", ":").replace("%3a", ":");
            json!({
                "urn": urn,
                "liked": i == 0,
                "count": if i == 0 { 12 } else { (i * 3) % 9 }
            })
        })
        .collect();
    json!({ "comments": items }).to_string()
}

fn query_num(qs: &str, key: &str) -> Option<usize> {
    qs.split('&')
        .find_map(|p| p.strip_prefix(&format!("{key}=")))
        .and_then(|s| s.parse().ok())
}
