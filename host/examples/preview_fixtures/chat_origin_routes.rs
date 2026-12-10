use std::time::Duration;

use sc_chat::ConvId;
use sc_chat::testkit::ME;
use sc_chat::testkit::fixtures::{answer, view};
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio::sync::watch;
use tokio::time::Instant;
use uuid::Uuid;

use super::chat_data::{PUBLIC_CONV_ID, conv_id, now_ms, user_id};
use super::chat_payloads::{INC, ok_json, peer_closed};
use super::chat_thread_data::PUBLIC_LAST_SEQ;
use super::chat_thread_lounge::PUBLIC_UNREAD;

const SYNC_HOLD_MAX: Duration = Duration::from_millis(20_000);

pub fn handle_thread_route(
    method: &str,
    path: &str,
    body: &[u8],
    next_seq: i64,
) -> Option<(u16, Vec<u8>)> {
    let now = now_ms();
    match (method, path) {
        ("POST", "/chat/public/open") => {
            let pub_id = ConvId::from_u128(PUBLIC_CONV_ID);
            let mut conv = view(pub_id, PUBLIC_LAST_SEQ);
            conv["kind"] = json!("public");
            conv["peer"] = Value::Null;
            conv["member_count"] = json!(148);
            conv["me"]["role"] = json!("owner");
            conv["me"]["last_read_seq"] = json!(PUBLIC_LAST_SEQ - i64::from(PUBLIC_UNREAD));
            conv["settings"] = json!({ "slow_mode_s": 15 });
            Some(ok(json!({
                "conversation": conv,
                "online": 148,
                "mute": null,
                "newcomer": null,
            })))
        }
        ("POST", "/chat/public/watch") | ("DELETE", "/chat/public/watch") => {
            Some((204, Vec::new()))
        }
        ("GET", "/chat/public/log") => Some(ok(json!({
            "entries": [
                {
                    "id": Uuid::from_u128(0x7001),
                    "by": ME,
                    "action": "slow_mode",
                    "target": format!("conversation:{}", ConvId::from_u128(PUBLIC_CONV_ID)),
                    "detail": { "seconds": 15 },
                    "ts": now - 900_000
                },
                {
                    "id": Uuid::from_u128(0x7002),
                    "by": ME,
                    "action": "moderator_add",
                    "target": format!("user:{}", user_id(1)),
                    "detail": {},
                    "ts": now - 7_200_000
                },
                {
                    "id": Uuid::from_u128(0x7003),
                    "by": user_id(1),
                    "action": "mute",
                    "target": "user:980",
                    "detail": { "seconds": 3600, "until": now + 1_800_000, "reason": "Flooding links" },
                    "ts": now - 1_800_000
                }
            ],
            "next": null
        }))),
        ("PUT", p) if p.starts_with("/chat/public/mutes/") => {
            let parsed: Value = serde_json::from_slice(body).unwrap_or_default();
            let sec = parsed["seconds"].as_i64().unwrap_or(600);
            Some(ok(json!({ "until": now + sec * 1000 })))
        }
        ("DELETE", p) if p.starts_with("/chat/public/mutes/") => Some((204, Vec::new())),
        ("PUT", p) if p.starts_with("/chat/public/bans/") => Some((204, Vec::new())),
        ("DELETE", p) if p.starts_with("/chat/public/bans/") => Some((204, Vec::new())),
        ("PUT", p) if p.starts_with("/chat/public/moderators/") => Some((204, Vec::new())),
        ("PUT", "/chat/public/slow-mode") => Some((204, Vec::new())),
        ("GET", p) if p.starts_with("/chat/rooms/") && p.ends_with("/preview") => {
            let code = p
                .trim_start_matches("/chat/rooms/")
                .trim_end_matches("/preview");
            let alive = code != "CLOSED";
            Some(ok(json!({
                "code": code,
                "title": "Midnight Synth Session",
                "host": {
                    "id": user_id(1),
                    "name": "Mila Novak",
                    "avatar_url": "https://i1.sndcdn.com/artworks-acid-rain-t200x200.png"
                },
                "track": {
                    "urn": "soundcloud:tracks:104",
                    "title": "HOME - Resonance",
                    "artist": "HOME",
                    "artwork_url": "https://i1.sndcdn.com/artworks-resonance-t200x200.png",
                    "duration_ms": 212_000
                },
                "listeners": 7,
                "capacity": 20,
                "public": true,
                "alive": alive,
                "star_host": true,
                "cover": {
                    "url": "https://i1.sndcdn.com/artworks-im-god-t200x200.png",
                    "accent": 1
                },
                "backdrop": null
            })))
        }
        ("POST", p) if p.starts_with("/chat/conversations/") && p.ends_with("/messages") => {
            Some(ok(json!({
                "seq": next_seq,
                "ts": now,
                "expires_at": null
            })))
        }
        ("DELETE", p) if p.starts_with("/chat/conversations/") && p.contains("/messages/") => {
            Some((204, Vec::new()))
        }
        ("GET", p) if p.starts_with("/chat/conversations/") && p.ends_with("/messages") => {
            Some(ok(json!({ "messages": [], "more": false })))
        }
        ("GET", p) if p.starts_with("/chat/conversations/") && p.ends_with("/members") => {
            Some(ok(json!([
                member(ME, "owner"),
                member(&user_id(1), "admin"),
                member(&user_id(2), "member"),
                member(&user_id(3), "member"),
                member(&user_id(4), "member")
            ])))
        }
        ("POST", p) if p.starts_with("/chat/conversations/") && p.ends_with("/members") => {
            Some(ok(json!([
                member(ME, "owner"),
                member(&user_id(1), "admin"),
                member(&user_id(2), "member"),
                member(&user_id(3), "member"),
                member(&user_id(4), "member"),
                member(&user_id(5), "member")
            ])))
        }
        ("PATCH", p) if p.starts_with("/chat/conversations/") && p.contains("/members/") => {
            let uid = p.rsplit('/').next().unwrap_or("501");
            let parsed: Value = serde_json::from_slice(body).unwrap_or_default();
            let role = parsed["role"].as_str().unwrap_or("admin");
            Some(ok(member(uid, role)))
        }
        ("DELETE", p) if p.starts_with("/chat/conversations/") && p.contains("/members/") => {
            Some((204, Vec::new()))
        }
        ("POST", p) if p.starts_with("/chat/conversations/") && p.ends_with("/invites") => {
            let raw = p
                .trim_start_matches("/chat/conversations/")
                .trim_end_matches("/invites");
            let id = ConvId::parse_str(raw).unwrap_or_else(|_| conv_id(2));
            Some(ok(json!({
                "token": "SYNTHCLUB99",
                "conversation_id": id,
                "expires_at": now + 86_400_000 * 7,
                "uses_left": null
            })))
        }
        ("DELETE", p) if p.starts_with("/chat/invites/") => Some((204, Vec::new())),
        ("POST", p) if p.starts_with("/chat/invites/") && p.ends_with("/join") => {
            Some(ok(json!({ "conversation_id": conv_id(2), "joined": true })))
        }
        ("PATCH", p) if p.starts_with("/chat/conversations/") => {
            let raw = p.trim_start_matches("/chat/conversations/");
            let id = ConvId::parse_str(raw).unwrap_or_else(|_| conv_id(1));
            Some(ok(view(id, 10)))
        }
        ("GET", p) if p.starts_with("/chat/conversations/") && !p[20..].contains('/') => {
            let raw = p.trim_start_matches("/chat/conversations/");
            let id = ConvId::parse_str(raw).unwrap_or_else(|_| conv_id(1));
            Some(ok(super::chat_room_data::conv_view_with_backdrop(id)))
        }
        _ => None,
    }
}

fn member(uid: &str, role: &str) -> Value {
    json!({
        "user_id": uid,
        "role": role,
        "state": "active",
        "accepted": true,
        "joined_seq": 0,
        "invited_by": null
    })
}

fn ok(value: Value) -> (u16, Vec<u8>) {
    (200, serde_json::to_vec(&value).unwrap())
}

pub async fn hold_sync(
    sync_tx: &watch::Sender<Option<Value>>,
    socket: &mut TcpStream,
    body: &[u8],
) -> Option<(u16, Vec<u8>)> {
    let asked: Value = serde_json::from_slice(body).unwrap_or_default();
    let asked_pos = asked["pos"].as_u64().unwrap_or(0);
    let mut rx = sync_tx.subscribe();
    let deadline = Instant::now() + SYNC_HOLD_MAX;
    loop {
        if let Some(payload) = rx.borrow().clone()
            && payload["pos"].as_u64().unwrap_or(0) > asked_pos
        {
            return Some(ok_json(payload));
        }
        tokio::select! {
            res = rx.changed() => {
                if res.is_err() {
                    return Some(ok_json(answer(asked_pos, INC, Vec::new())));
                }
            }
            _ = tokio::time::sleep_until(deadline) => {
                return Some(ok_json(answer(asked_pos, INC, Vec::new())));
            }
            _ = peer_closed(socket) => return None,
        }
    }
}
