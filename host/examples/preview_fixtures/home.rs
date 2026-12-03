use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

use super::home_tracks::{EXTRA_SEEDS, SeedRow};
use super::media;

pub fn seed_extra_covers(images_dir: &Path) {
    for &(_, _, _, _, _, _, slug, palette) in &EXTRA_SEEDS {
        media::write_cover(images_dir, &cover_url(slug), palette);
    }
}

pub fn extra_duration(track_id: u64) -> Option<u64> {
    EXTRA_SEEDS
        .iter()
        .find(|row| row.0 == track_id)
        .map(|row| row.4)
}

pub fn answer_home(hit: &Hit, base_tracks: &[Value]) -> Option<Reply> {
    let path = hit.path.split('?').next().unwrap_or("");
    let all = merged_tracks(base_tracks);
    match path {
        "/recommendations" => Some(Reply::json(200, &recommendations_json(&all))),
        "/recommendations/wave" => Some(Reply::json(200, &wave_batch_json(&all))),
        "/me/likes/tracks" => Some(Reply::json(
            200,
            &json!({ "collection": all, "next_href": Value::Null }).to_string(),
        )),
        "/superlikes" => Some(Reply::json(
            200,
            &json!({
                "items": pick(&all, &[0, 3, 5, 7, 10, 12]),
                "next_cursor": Value::Null,
            })
            .to_string(),
        )),
        "/me/followings/tracks" => Some(Reply::json(200, &releases_json(&all))),
        "/me/followings" => Some(Reply::json(200, &followings_json(&all))),
        "/me/likes/playlists" => Some(Reply::json(200, &playlists_json(&all))),
        "/history" => Some(Reply::json(200, &history_json(&all))),
        p if p.starts_with("/artists/") && p.ends_with("/tracks") => {
            Some(Reply::json(200, &artist_tracks_json(p, &all)))
        }
        p if p.starts_with("/lyrics/") => Some(Reply::json(200, &lyrics_json(p))),
        _ => None,
    }
}

fn cover_url(slug: &str) -> String {
    format!("https://i1.sndcdn.com/artworks-{slug}-t200x200.png")
}

fn merged_tracks(base: &[Value]) -> Vec<Value> {
    let mut out = base.to_vec();
    for seed in &EXTRA_SEEDS {
        out.push(extra_track_json(seed, None));
    }
    out
}

fn extra_track_json(seed: &SeedRow, created_at: Option<String>) -> Value {
    let &(id, title, user_id, username, duration_ms, plays, slug, _) = seed;
    let cover = cover_url(slug);
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": duration_ms,
        "playback_count": plays,
        "created_at": created_at.unwrap_or_else(|| "2026-11-28T12:00:00Z".to_owned()),
        "artwork_url": cover,
        "waveform_url": format!("https://wave.sndcdn.com/{slug}.png"),
        "user": {
            "id": user_id,
            "urn": format!("soundcloud:users:{user_id}"),
            "username": username,
            "avatar_url": cover,
            "followers_count": 48_000 + id * 910,
        },
    })
}

fn pick(all: &[Value], indices: &[usize]) -> Vec<Value> {
    indices
        .iter()
        .filter_map(|&i| all.get(i).cloned())
        .collect()
}

fn urns(tracks: &[Value]) -> Vec<String> {
    tracks
        .iter()
        .filter_map(|t| t["urn"].as_str().map(str::to_owned))
        .collect()
}

fn recommendations_json(all: &[Value]) -> String {
    let wave = pick(all, &[0, 1, 2, 3, 4, 5, 6, 7]);
    let same_vibe = pick(all, &[3, 5, 6, 7, 8, 9]);
    let deep_cuts = pick(all, &[10, 11, 12, 13, 14, 15]);
    let adj_tracks = pick(all, &[6, 7, 8, 12]);
    let discover = pick(all, &[16, 17, 18, 19, 20, 21]);
    let neighbors: Vec<Value> = adj_tracks
        .iter()
        .map(|t| {
            json!({
                "artist_id": t["user"]["id"].to_string(),
                "artist_name": t["user"]["username"],
                "avatar_url": t["artwork_url"],
                "track_id": t["urn"],
            })
        })
        .collect();
    json!({
        "clusters": [
            { "id": "wave", "title": "Wave", "track_ids": urns(&wave), "tracks": wave },
            { "id": "same_vibe", "title": "Same vibe", "track_ids": urns(&same_vibe), "tracks": same_vibe },
            { "id": "deep_cuts", "title": "Deeper", "track_ids": urns(&deep_cuts), "tracks": deep_cuts },
            { "id": "adjacent", "title": "Adjacent worlds", "track_ids": urns(&adj_tracks), "tracks": adj_tracks, "neighbors": neighbors },
            { "id": "discover", "title": "Discover", "track_ids": urns(&discover), "tracks": discover },
        ]
    })
    .to_string()
}

fn wave_batch_json(all: &[Value]) -> String {
    let mut tracks = pick(all, &[0, 3, 5, 6, 7, 10]);
    for (idx, item) in tracks.iter_mut().enumerate() {
        if let Some(obj) = item.as_object_mut() {
            obj.insert(
                "highlight".into(),
                json!({ "startMs": 42_000 + (idx as u64) * 9_000, "lengthMs": 15_000 }),
            );
        }
    }
    json!({ "tracks": tracks, "cursor": "" }).to_string()
}

fn releases_json(all: &[Value]) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(1_796_000_000);
    let mut items = Vec::new();
    for (i, idx) in [5, 6, 7, 8, 9, 10].iter().enumerate() {
        if let Some(mut tr) = all.get(*idx).cloned() {
            let secs = now.saturating_sub((i as u64 + 1) * 86_400);
            if let Some(obj) = tr.as_object_mut() {
                obj.insert("created_at".into(), Value::String(iso_utc(secs)));
            }
            items.push(tr);
        }
    }
    json!({ "collection": items, "next_href": Value::Null }).to_string()
}

fn followings_json(all: &[Value]) -> String {
    let users: Vec<Value> = pick(all, &[0, 1, 2, 3, 4, 5, 6, 7])
        .into_iter()
        .map(|t| {
            let mut user = t["user"].clone();
            if let Some(obj) = user.as_object_mut() {
                obj.entry("avatar_url").or_insert(t["artwork_url"].clone());
                obj.entry("followers_count").or_insert(json!(124_000));
            }
            user
        })
        .collect();
    json!({ "collection": users, "next_href": Value::Null }).to_string()
}

fn playlists_json(all: &[Value]) -> String {
    let names = [
        ("501", "Night Drive", 0, 24),
        ("502", "After Hours", 1, 18),
        ("503", "Analog Fog", 2, 31),
        ("504", "Neon Highway", 3, 15),
        ("505", "Deep Focus", 5, 42),
        ("506", "Late Rain", 7, 19),
    ];
    let items: Vec<Value> = names
        .iter()
        .map(|(id, title, idx, count)| {
            let tr = &all[*idx];
            json!({
                "id": id.parse::<u64>().unwrap_or(501),
                "urn": format!("soundcloud:playlists:{id}"),
                "title": title,
                "artwork_url": tr["artwork_url"],
                "track_count": count,
                "user": tr["user"],
            })
        })
        .collect();
    json!({ "collection": items, "next_href": Value::Null }).to_string()
}

fn history_json(all: &[Value]) -> String {
    let entries: Vec<Value> = pick(all, &[0, 5, 3, 6, 1, 2, 4])
        .into_iter()
        .enumerate()
        .map(|(i, track)| {
            json!({
                "track": track,
                "playedAt": 1_796_000_000_000i64 - (i as i64) * 300_000,
            })
        })
        .collect();
    json!({ "items": entries, "total": entries.len() }).to_string()
}

fn artist_tracks_json(path: &str, all: &[Value]) -> String {
    let target = path
        .trim_start_matches("/artists/")
        .trim_end_matches("/tracks")
        .parse::<u64>()
        .ok();
    let matching: Vec<Value> = all
        .iter()
        .filter(|t| target.is_some() && t["user"]["id"].as_u64() == target)
        .cloned()
        .collect();
    let list = if matching.is_empty() {
        pick(all, &[6, 7, 8])
    } else {
        matching
    };
    json!({ "collection": list }).to_string()
}

fn lyrics_json(path: &str) -> String {
    if !path.contains("101") {
        return json!({ "status": "none" }).to_string();
    }
    let lrc = concat!(
        "[01:02.00] Neon signs are humming on an empty road\n",
        "[01:07.00] We keep on driving till the morning glow\n",
        "[01:13.00] The radio is fading into static rain\n",
        "[01:20.00] Another mile, another quiet lane\n",
    );
    json!({ "status": "found", "source": "lrclib", "syncedLrc": lrc }).to_string()
}

fn iso_utc(secs: u64) -> String {
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let (y, m, d) = civil_from_days(days as i64);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (y + i64::from(m <= 2), m as u32, d as u32)
}
