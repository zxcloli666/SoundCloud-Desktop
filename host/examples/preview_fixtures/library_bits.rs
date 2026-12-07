use std::fs;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sc_api::testing::{Hit, Reply};
use scd_host::Setup;
use serde_json::{Value, json};

struct State {
    superlikes: Option<Vec<String>>,
    extra_releases: Vec<Value>,
    seq: u64,
}

fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(State {
            superlikes: None,
            extra_releases: Vec::new(),
            seq: 0,
        })
    })
}

pub fn limit_mode() -> bool {
    std::env::var("SCD_PREVIEW_SUPERLIKE_LIMIT").ok().as_deref() == Some("1")
}

pub fn watch_releases_mode() -> bool {
    std::env::var("SCD_PREVIEW_WATCH_RELEASES").ok().as_deref() == Some("1")
}

pub fn configure(setup: &mut Setup) {
    if watch_releases_mode() {
        setup.library_timing.release_first = Duration::from_millis(250);
        setup.library_timing.release_every = Duration::from_millis(350);
    }
}

pub fn seed_profile(root: &Path) {
    if !watch_releases_mode() {
        return;
    }
    let seen = json!({
        "state": {
            "owner": "soundcloud:users:7",
            "urns": [
                "soundcloud:tracks:106",
                "soundcloud:tracks:107",
                "soundcloud:tracks:108",
                "soundcloud:tracks:109",
                "soundcloud:tracks:110",
                "soundcloud:tracks:111",
            ],
        },
        "version": 0,
    });
    fs::write(root.join("sc-releases-seen.json"), seen.to_string()).unwrap();
}

fn ensure_superlikes<'a>(guard: &'a mut State, all: &[Value]) -> &'a mut Vec<String> {
    guard.superlikes.get_or_insert_with(|| {
        let indices: &[usize] = if limit_mode() {
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]
        } else {
            &[0, 3, 5, 7, 10, 12]
        };
        indices
            .iter()
            .filter_map(|&i| {
                all.get(i)
                    .and_then(|t| t["urn"].as_str())
                    .map(str::to_owned)
            })
            .collect()
    })
}

fn quota_json(used: usize) -> Value {
    if limit_mode() {
        json!({ "used": used, "limit": 10 })
    } else {
        json!({ "used": used, "limit": Value::Null })
    }
}

pub fn answer_library_bits(hit: &Hit, all: &[Value]) -> Option<Reply> {
    let path = hit.path.split('?').next().unwrap_or("");
    if hit.method == "POST" && path == "/__preview/push_release" {
        let (urn, artist, title) = push_release_item(all);
        return Some(Reply::json(
            200,
            &json!({ "ok": true, "urn": urn, "artist": artist, "title": title }).to_string(),
        ));
    }
    match (hit.method.as_str(), path) {
        ("GET", "/superlikes/quota") => {
            let mut guard = state().lock().unwrap();
            let used = ensure_superlikes(&mut guard, all).len();
            Some(Reply::json(200, &quota_json(used).to_string()))
        }
        ("GET", "/superlikes") => {
            let mut guard = state().lock().unwrap();
            let urns = ensure_superlikes(&mut guard, all).clone();
            drop(guard);
            let items: Vec<Value> = urns
                .iter()
                .filter_map(|u| {
                    all.iter()
                        .find(|t| t["urn"].as_str() == Some(u.as_str()))
                        .cloned()
                })
                .collect();
            Some(Reply::json(
                200,
                &json!({ "collection": items, "next_href": Value::Null }).to_string(),
            ))
        }
        ("POST" | "DELETE", p) if p.starts_with("/superlikes/") && p != "/superlikes/order" => {
            let raw = p.trim_start_matches("/superlikes/");
            let urn = raw.replace("%3A", ":").replace("%3a", ":");
            let mut guard = state().lock().unwrap();
            let list = ensure_superlikes(&mut guard, all);
            if hit.method == "DELETE" {
                list.retain(|u| u != &urn);
                let used = list.len();
                return Some(Reply::json(200, &quota_json(used).to_string()));
            }
            if limit_mode() && list.len() >= 10 && !list.contains(&urn) {
                return Some(Reply::json(402, r#"{"code":"superlike_limit_reached"}"#));
            }
            if !list.contains(&urn) {
                list.insert(0, urn);
            }
            let used = list.len();
            Some(Reply::json(200, &quota_json(used).to_string()))
        }
        _ => None,
    }
}

pub fn extra_releases() -> Vec<Value> {
    state().lock().unwrap().extra_releases.clone()
}

fn push_release_item(all: &[Value]) -> (String, String, String) {
    let mut guard = state().lock().unwrap();
    guard.seq += 1;
    let seq = guard.seq;
    let id = 99_000 + seq;
    let urn = format!("soundcloud:tracks:{id}");
    let artist = "Lorn".to_owned();
    let title = format!("Midnight Signal #{seq}");
    let cover = all
        .get(1)
        .and_then(|t| t["artwork_url"].as_str())
        .unwrap_or("https://i1.sndcdn.com/artworks-acid-rain-t200x200.png");
    let now = iso_now();
    let track = json!({
        "id": id,
        "urn": urn,
        "title": title,
        "genre": "Electronic",
        "duration": 218_000,
        "playback_count": 14_200,
        "likes_count": 920,
        "created_at": now,
        "artwork_url": cover,
        "waveform_url": "https://wave.sndcdn.com/acid-rain.png",
        "user": {
            "id": 12,
            "urn": "soundcloud:users:12",
            "username": artist,
            "avatar_url": cover,
        }
    });
    guard.extra_releases.insert(0, track);
    (urn, artist, title)
}

fn iso_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(1_796_000_000);
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!(
        "{:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        y + i64::from(m <= 2),
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}
