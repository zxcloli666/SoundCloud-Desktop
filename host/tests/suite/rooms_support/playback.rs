use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use sc_api::testing::{Gate, Hit, Reply, Server};
use serde_json::{Value, json};

use crate::common::USER;

use super::{CREATED_AT, HOST_CODE, silent_wav};

pub fn track_with_art(id: u64, art: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": format!("Track {id}"),
        "duration": 60_000,
        "artwork_url": art,
        "permalink_url": format!("https://soundcloud.com/fixture/track-{id}"),
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" }
    })
}

pub async fn playback_rooms_server(tracks: HashMap<String, Value>) -> Server {
    let cur: Arc<Mutex<(u64, Option<Value>)>> = Arc::new(Mutex::new((1, None)));
    let gate = Gate::closed();
    let tracks = Arc::new(tracks);
    Server::start(move |hit: &Hit| {
        let path = hit.path.split('?').next().unwrap_or("");
        let poll = hit.path.contains("since=");
        let render = |ver: u64, tr: &Option<Value>| {
            let urn = tr.as_ref().and_then(|t| t["urn"].as_str());
            json!({
                "code": HOST_CODE,
                "hostId": "7",
                "version": ver,
                "createdAt": CREATED_AT,
                "members": [{ "userId": "7", "name": "fixture", "joinedAt": CREATED_AT }],
                "playback": {
                    "status": if tr.is_some() { "playing" } else { "idle" },
                    "track": tr,
                    "trackUrn": urn,
                    "positionMs": 0,
                    "at": CREATED_AT,
                    "rate": 1.0,
                    "crossfadeSec": 0
                },
                "public": false,
                "title": "Night Mix",
                "chatEnabled": true,
                "moderators": [],
                "muted": [],
                "slowModeS": 0,
                "links": true,
                "perks": { "starHost": false, "capacity": 10, "modsMax": 3 },
                "online": ["7"],
                "serverNow": CREATED_AT + 100
            })
            .to_string()
        };
        match (hit.method.as_str(), path) {
            ("GET", "/me") => Reply::json(200, USER),
            ("GET", "/me/subscription") => Reply::json(200, r#"{"premium":false}"#),
            ("POST", "/rooms") => {
                let g = cur.lock().unwrap();
                Reply::json(200, &render(g.0, &g.1))
            }
            ("PUT", p) if p == format!("/rooms/{HOST_CODE}/playback") => {
                let body: Value = serde_json::from_str(&hit.body).unwrap_or_default();
                let mut g = cur.lock().unwrap();
                g.0 += 1;
                if let Some(urn) = body["trackUrn"].as_str() {
                    g.1 = tracks.get(urn).cloned();
                }
                Reply::json(200, &render(g.0, &g.1))
            }
            ("GET", p) if p == format!("/rooms/{HOST_CODE}") => {
                let g = cur.lock().unwrap();
                let r = Reply::json(200, &render(g.0, &g.1));
                if poll { r.until(&gate) } else { r }
            }
            ("GET", p) if p.starts_with("/tracks/") && p.ends_with("/stream") => {
                Reply::json(307, "").header("location", "/audio/1")
            }
            ("GET", "/audio/1") => Reply::json(200, &silent_wav()).header("x-audio-quality", "hq"),
            _ => Reply::json(200, "{}"),
        }
    })
    .await
}
