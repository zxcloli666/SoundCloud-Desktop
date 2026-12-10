#![allow(dead_code)]

pub mod playback;

use std::sync::{Arc, Mutex, PoisonError};

use sc_api::testing::{Gate, Hit, Reply, Server, endpoints};
use scd_discord::{Activity, DriverError, Party, PresenceDriver};
use serde_json::{Value, json};

use crate::common::USER;

pub const HOST_CODE: &str = "H7K2MX";
pub const INVITE_CODE: &str = "K7M2QX";
pub const CREATED_AT: i64 = 1_700_000_000_000;

#[derive(Clone, Default)]
pub struct Parties(Arc<Mutex<Vec<Option<Party>>>>);

impl Parties {
    pub fn last(&self) -> Option<Option<Party>> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .last()
            .cloned()
    }
}

pub struct Recording(pub Parties);

impl PresenceDriver for Recording {
    fn connect(&mut self) -> Result<(), DriverError> {
        Ok(())
    }

    fn set(&mut self, activity: &Activity) -> Result<(), DriverError> {
        self.0
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(activity.party.clone());
        Ok(())
    }

    fn clear(&mut self) -> Result<(), DriverError> {
        Ok(())
    }

    fn close(&mut self) {}
}

pub struct RoomApiState {
    pub public: bool,
    pub version: u64,
    pub left: Vec<String>,
}

pub fn room_view(
    code: &str,
    host_id: &str,
    members: Value,
    online: Value,
    public: bool,
    version: u64,
) -> String {
    json!({
        "code": code,
        "hostId": host_id,
        "version": version,
        "createdAt": CREATED_AT,
        "members": members,
        "playback": { "status": "idle", "positionMs": 0, "at": CREATED_AT, "rate": 1.0, "crossfadeSec": 0 },
        "public": public,
        "title": "Night Mix",
        "chatEnabled": true,
        "moderators": [],
        "muted": [],
        "slowModeS": 0,
        "links": true,
        "perks": { "starHost": false, "capacity": 10, "modsMax": 3 },
        "online": online,
        "serverNow": CREATED_AT + 100
    })
    .to_string()
}

pub fn host_view(public: bool, version: u64) -> String {
    room_view(
        HOST_CODE,
        "7",
        json!([{ "userId": "7", "name": "fixture", "joinedAt": CREATED_AT }]),
        json!(["7"]),
        public,
        version,
    )
}

pub fn guest_view(code: &str) -> String {
    room_view(
        code,
        "99",
        json!([
            { "userId": "99", "name": "dj", "joinedAt": CREATED_AT },
            { "userId": "7", "name": "fixture", "joinedAt": CREATED_AT + 50 }
        ]),
        json!(["99", "7"]),
        false,
        2,
    )
}

pub async fn rooms_server() -> (Server, Arc<Mutex<RoomApiState>>, Gate) {
    let state = Arc::new(Mutex::new(RoomApiState {
        public: false,
        version: 1,
        left: Vec::new(),
    }));
    let gate = Gate::closed();
    let shared = Arc::clone(&state);
    let poll_gate = gate.clone();
    let server = Server::start(move |hit: &Hit| {
        let path = hit.path.split('?').next().unwrap_or("");
        let poll = hit.path.contains("since=");
        let gated = |body: String| {
            let reply = Reply::json(200, &body);
            if poll { reply.until(&poll_gate) } else { reply }
        };
        match (hit.method.as_str(), path) {
            ("GET", "/me") => Reply::json(200, USER),
            ("GET", "/me/subscription") => Reply::json(200, r#"{"premium":false}"#),
            ("GET", "/rooms/public") => Reply::json(
                200,
                &json!({
                    "collection": [{
                        "hostId": "99", "title": "Open Floor", "hostName": "dj",
                        "status": "playing", "listeners": 2, "capacity": 10,
                        "full": false, "starHost": false, "createdAt": CREATED_AT
                    }]
                })
                .to_string(),
            ),
            ("POST", "/rooms") => {
                let mut guard = shared.lock().unwrap();
                guard.public = false;
                guard.version = 1;
                Reply::json(200, &host_view(guard.public, guard.version))
            }
            ("PUT", p) if p == format!("/rooms/{HOST_CODE}/visibility") => {
                let body: Value = serde_json::from_str(&hit.body).unwrap_or_default();
                let mut guard = shared.lock().unwrap();
                guard.public = body["public"].as_bool().unwrap_or(false);
                guard.version += 1;
                Reply::json(200, &host_view(guard.public, guard.version))
            }
            ("POST", p) if p == format!("/rooms/{INVITE_CODE}/members") => {
                Reply::json(200, &guest_view(INVITE_CODE))
            }
            ("GET", p) if p == format!("/rooms/{HOST_CODE}") => {
                let guard = shared.lock().unwrap();
                gated(host_view(guard.public, guard.version))
            }
            ("GET", p) if p == format!("/rooms/{INVITE_CODE}") => gated(guest_view(INVITE_CODE)),
            ("DELETE", p) if p.starts_with("/rooms/") && p.ends_with("/members/me") => {
                let code = p
                    .trim_start_matches("/rooms/")
                    .trim_end_matches("/members/me");
                shared.lock().unwrap().left.push(code.to_owned());
                Reply::json(200, "{}")
            }
            ("GET", p) if p.starts_with("/tracks/") && p.ends_with("/stream") => {
                Reply::json(307, "").header("location", "/audio/1")
            }
            ("GET", "/audio/1") => Reply::json(200, &silent_wav()).header("x-audio-quality", "hq"),
            _ => Reply::json(200, "{}"),
        }
    })
    .await;
    (server, state, gate)
}

pub fn silent_wav() -> String {
    let samples: u32 = 8_000 * 60;
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((36 + samples).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(8u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(samples.to_le_bytes());
    bytes.resize(bytes.len() + samples as usize, b'@');
    String::from_utf8(bytes).unwrap()
}

pub fn track() -> Value {
    json!({
        "id": 1, "urn": "soundcloud:tracks:1", "title": "Room Track", "duration": 60_000,
        "permalink_url": "https://soundcloud.com/fixture/room-track",
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" }
    })
}

pub fn store_slice(host: &scd_host::Host, key: &str) -> Value {
    (*host.app().store().get(key).unwrap().value).clone()
}

pub fn point_api(setup: &mut scd_host::Setup, base: String) {
    let status = setup.api.status.clone();
    setup.api = endpoints(&base, &base, &status);
    setup.bases.api = base.clone();
    setup.bases.api_star = base.clone();
    setup.bases.stream = base.clone();
    setup.bases.stream_star = base.clone();
    setup.bases.storage = base.clone();
    setup.bases.storage_star = base;
}
