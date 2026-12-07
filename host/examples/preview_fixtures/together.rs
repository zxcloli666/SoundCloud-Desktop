use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::Duration;

use sc_api::testing::{Gate, Hit, Reply};
use serde_json::{Value, json};

use super::together_data::{
    RoomMock, cover, default_host_room, guest_room, now_ms, open_rooms_json, render_room,
    room_track,
};

static ROOM: LazyLock<Mutex<RoomMock>> = LazyLock::new(|| Mutex::new(default_host_room()));
static NEXT_GUEST: AtomicU64 = AtomicU64::new(300);

fn bump_and_wake(room: &mut RoomMock) {
    room.version += 1;
    let old_gate = std::mem::replace(&mut room.poll_gate, Gate::closed());
    old_gate.open();
}

pub fn apply_room_settings(patch: &Value) {
    let mut room = ROOM.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(t) = patch.get("title").and_then(Value::as_str) {
        room.title = t.to_owned();
    }
    if let Some(bg) = patch.get("backdrop") {
        room.backdrop_preset = bg.get("id").and_then(Value::as_str).map(str::to_owned);
    }
    bump_and_wake(&mut room);
}

pub fn push_room_suggest_event(track: &Value) {
    super::chat::push_room_system(
        "41",
        json!({ "type": "suggest", "user_id": "41", "name": "Mika", "track": track }),
    );
}

pub fn answer_together(hit: &Hit) -> Option<Reply> {
    let path = hit.path.split('?').next().unwrap_or("");
    let poll = hit.path.contains("since=");
    match (hit.method.as_str(), path) {
        ("GET", "/rooms/public") => Some(Reply::json(200, &open_rooms_json())),
        ("POST", "/rooms") => {
            let body: Value = serde_json::from_str(&hit.body).unwrap_or_default();
            let mut room = ROOM.lock().unwrap_or_else(PoisonError::into_inner);
            *room = default_host_room();
            if let Some(pub_flag) = body["public"].as_bool() {
                room.public = pub_flag;
            }
            Some(Reply::json(200, &render_room(&room)))
        }
        ("POST", p) if p.starts_with("/rooms/public/") && p.ends_with("/members") => {
            let host_id = p
                .trim_start_matches("/rooms/public/")
                .trim_end_matches("/members");
            let mut room = ROOM.lock().unwrap_or_else(PoisonError::into_inner);
            *room = guest_room("OPEN8X", host_id, "Mika");
            Some(Reply::json(200, &render_room(&room)))
        }
        ("POST", p) if p.starts_with("/rooms/") && p.ends_with("/members") => {
            let code = p.trim_start_matches("/rooms/").trim_end_matches("/members");
            if code == "CLOSED" {
                return Some(Reply::json(404, r#"{"error":"not_found"}"#));
            }
            let mut room = ROOM.lock().unwrap_or_else(PoisonError::into_inner);
            *room = guest_room(code, "200", "Mika");
            Some(Reply::json(200, &render_room(&room)))
        }
        ("PUT", p) if p.starts_with("/rooms/") && p.ends_with("/visibility") => {
            let body: Value = serde_json::from_str(&hit.body).unwrap_or_default();
            let mut room = ROOM.lock().unwrap_or_else(PoisonError::into_inner);
            room.public = body["public"].as_bool().unwrap_or(room.public);
            bump_and_wake(&mut room);
            Some(Reply::json(200, &render_room(&room)))
        }
        ("PUT", p) if p.starts_with("/rooms/") && p.ends_with("/playback") => {
            let body: Value = serde_json::from_str(&hit.body).unwrap_or_default();
            let mut room = ROOM.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(urn) = body["trackUrn"].as_str() {
                let tracks = super::tracks();
                if let Some(idx) = tracks.iter().position(|t| t["urn"].as_str() == Some(urn)) {
                    room.track_idx = idx;
                }
            }
            if let Some(status) = body["status"].as_str() {
                room.playing = status == "playing";
            }
            if let Some(pos) = body["positionMs"].as_u64() {
                room.position_ms = pos;
                room.playback_at = now_ms();
            }
            bump_and_wake(&mut room);
            Some(Reply::json(200, &render_room(&room)))
        }
        ("POST", p) if p.starts_with("/rooms/") && p.ends_with("/ready") => {
            let mut room = ROOM.lock().unwrap_or_else(PoisonError::into_inner);
            bump_and_wake(&mut room);
            Some(Reply::json(200, &render_room(&room)))
        }
        ("DELETE", p) if p.starts_with("/rooms/") && p.ends_with("/members/me") => {
            Some(Reply::json(200, "{}"))
        }
        ("GET", p) if p.starts_with("/rooms/") && !p[7..].contains('/') => {
            let room = ROOM.lock().unwrap_or_else(PoisonError::into_inner);
            let since = hit
                .path
                .split("since=")
                .nth(1)
                .and_then(|s| s.split('&').next())
                .and_then(|s| s.parse::<u64>().ok());
            if poll && since == Some(room.version) {
                let gate = room.poll_gate.clone();
                let body = render_room(&room);
                drop(room);
                return Some(
                    Reply::json(200, &body)
                        .after(Duration::from_millis(10))
                        .until(&gate),
                );
            }
            Some(Reply::json(200, &render_room(&room)))
        }
        ("POST", "/_preview/rooms/member_join") => {
            let mut room = ROOM.lock().unwrap_or_else(PoisonError::into_inner);
            let id = NEXT_GUEST.fetch_add(1, Ordering::Relaxed).to_string();
            let urn = room_track(room.track_idx)["urn"]
                .as_str()
                .unwrap_or("")
                .to_owned();
            room.members.push(json!({
                "userId": id,
                "name": format!("Guest {id}"),
                "avatarUrl": cover("im-god"),
                "joinedAt": now_ms(),
                "readyUrn": urn,
            }));
            room.online.push(id);
            bump_and_wake(&mut room);
            Some(Reply::json(200, &render_room(&room)))
        }
        ("POST", "/_preview/rooms/member_leave") => {
            let mut room = ROOM.lock().unwrap_or_else(PoisonError::into_inner);
            if room.members.len() > 2
                && let Some(removed) = room.members.pop()
                && let Some(uid) = removed["userId"].as_str()
            {
                room.online.retain(|id| id != uid);
            }
            bump_and_wake(&mut room);
            Some(Reply::json(200, &render_room(&room)))
        }
        ("POST", "/_preview/rooms/host_track") => {
            let mut room = ROOM.lock().unwrap_or_else(PoisonError::into_inner);
            room.track_idx = (room.track_idx + 1) % super::tracks().len();
            room.position_ms = 0;
            room.playback_at = now_ms();
            let tr = room_track(room.track_idx);
            bump_and_wake(&mut room);
            let out = render_room(&room);
            drop(room);
            super::chat::push_room_system(
                "7",
                json!({
                    "type": "track",
                    "urn": tr["urn"],
                    "title": tr["title"],
                    "artist": tr["user"]["username"],
                    "artwork_url": tr["artwork_url"],
                    "duration_ms": tr["duration"],
                }),
            );
            Some(Reply::json(200, &out))
        }
        ("POST", "/_preview/rooms/drift") => {
            let mut room = ROOM.lock().unwrap_or_else(PoisonError::into_inner);
            room.position_ms = room.position_ms.saturating_add(4_500);
            room.playback_at = now_ms();
            bump_and_wake(&mut room);
            Some(Reply::json(200, &render_room(&room)))
        }
        _ => None,
    }
}
