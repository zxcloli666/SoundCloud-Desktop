use std::sync::{Mutex, OnceLock};

use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

use super::collection_album::{album_outrun_json, answer_user, answer_user_playlists};
use super::library::genre_for;

const MEGA_TOTAL: usize = 2005;
const ADJ: [&str; 12] = [
    "Velvet", "Midnight", "Glass", "Static", "Solar", "Neon", "Quiet", "Drifting", "Analog",
    "Warm", "Silver", "Amber",
];
const NOUN: [&str; 12] = [
    "Horizon", "Signal", "Pulse", "Transit", "Echo", "Current", "Mirror", "Corridor", "Tide",
    "Circuit", "Skyline", "Drift",
];
const ARTISTS: [&str; 10] = [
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
];

#[derive(Clone)]
struct PlaylistSnap {
    title: String,
    description: String,
    sharing: String,
    urns: Option<Vec<String>>,
}

impl PlaylistSnap {
    fn count(&self) -> usize {
        self.urns.as_ref().map_or(MEGA_TOTAL, Vec::len)
    }
}

struct PlaylistState {
    live: PlaylistSnap,
    stale: Option<(PlaylistSnap, [u8; 3])>,
}

impl PlaylistState {
    fn snapshot_stale(&mut self) {
        self.stale = Some((self.live.clone(), [1, 1, 1]));
    }

    fn read(&mut self, slot: usize) -> PlaylistSnap {
        if let Some((snap, left)) = self.stale.as_mut()
            && left[slot] > 0
        {
            left[slot] -= 1;
            return snap.clone();
        }
        self.live.clone()
    }
}

fn state() -> &'static Mutex<PlaylistState> {
    static STATE: OnceLock<Mutex<PlaylistState>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(PlaylistState {
            live: PlaylistSnap {
                title: "Night Drive".to_owned(),
                description: "Late-night synthwave, analog haze, and nocturnal electronics for long highway runs."
                    .to_owned(),
                sharing: "public".to_owned(),
                urns: None,
            },
            stale: None,
        })
    })
}

fn mega_tracks(all: &[Value]) -> Vec<Value> {
    let base_len = all.len().max(1);
    let mut items = Vec::with_capacity(MEGA_TOTAL);
    for (idx, tr) in all.iter().take(4).enumerate() {
        let mut t = tr.clone();
        if let Some(o) = t.as_object_mut() {
            o.entry("release_year").or_insert(json!(2013 + idx));
        }
        items.push(t);
    }
    if let Some(first) = items.first().cloned() {
        items.push(first);
    }
    while items.len() < MEGA_TOTAL {
        let i = items.len();
        let id = 60_000 + i as u64;
        let tpl = &all[i % base_len];
        let a = ADJ[i % ADJ.len()];
        let n = NOUN[(i / ADJ.len()) % NOUN.len()];
        let artist = ARTISTS[i % ARTISTS.len()];
        let num = (i / (ADJ.len() * NOUN.len())) + 1;
        let plays = 22_000 + ((i as u64 * 7919) % 3_900_000);
        let duration = 165_000 + ((i as u64 * 1733) % 185_000);
        let year = 2014 + (i % 13) as u32;
        items.push(json!({
            "id": id,
            "urn": format!("soundcloud:tracks:{id}"),
            "title": format!("{artist} - {a} {n} {num:02}"),
            "genre": genre_for(i),
            "release_year": year,
            "duration": duration,
            "playback_count": plays,
            "likes_count": plays / 18 + 85,
            "reposts_count": plays / 90 + 11,
            "created_at": format!("{year}-06-15T12:00:00Z"),
            "artwork_url": tpl["artwork_url"],
            "waveform_url": tpl["waveform_url"],
            "user": {
                "id": 800 + (i % ARTISTS.len()),
                "urn": format!("soundcloud:users:{}", 800 + (i % ARTISTS.len())),
                "username": artist,
                "avatar_url": tpl["artwork_url"],
            }
        }));
    }
    items
}

fn current_tracks(all: &[Value]) -> Vec<Value> {
    let base = mega_tracks(all);
    let custom = state().lock().unwrap().read(2).urns;
    let Some(order) = custom else {
        return base;
    };
    let mut map = std::collections::HashMap::with_capacity(base.len());
    for tr in &base {
        if let Some(u) = tr["urn"].as_str() {
            map.entry(u.to_owned()).or_insert_with(|| tr.clone());
        }
    }
    order.iter().filter_map(|u| map.get(u).cloned()).collect()
}

pub fn answer_collection(hit: &Hit, all: &[Value]) -> Option<Reply> {
    let path = hit.path.split('?').next().unwrap_or("");
    let method = hit.method.as_str();
    match (method, path) {
        ("GET", "/playlists/soundcloud%3Aplaylists%3A501") => {
            let snap = state().lock().unwrap().read(0);
            let count = snap.count();
            let cover = all.first().and_then(|t| t["artwork_url"].as_str());
            let body = json!({
                "id": 501,
                "urn": "soundcloud:playlists:501",
                "title": snap.title,
                "description": snap.description,
                "genre": "Synthwave",
                "sharing": snap.sharing,
                "track_count": count,
                "likes_count": 342,
                "duration": (count as u64) * 232_000,
                "last_modified": "2026-11-29T20:15:00Z",
                "label_name": "Nocturne Records",
                "permalink_url": "https://soundcloud.com/loli/sets/night-drive",
                "artwork_url": cover,
                "user": {
                    "id": 7,
                    "urn": "soundcloud:users:7",
                    "username": "loli",
                    "avatar_url": cover,
                    "followers_count": 4_280,
                    "track_count": 36
                }
            });
            Some(Reply::json(200, &body.to_string()))
        }
        ("PUT", "/playlists/soundcloud%3Aplaylists%3A501") => {
            if let Ok(v) = serde_json::from_str::<Value>(&hit.body) {
                let mut st = state().lock().unwrap();
                st.snapshot_stale();
                if let Some(t) = v.pointer("/playlist/title").and_then(Value::as_str) {
                    st.live.title = t.to_owned();
                }
                if let Some(d) = v.pointer("/playlist/description").and_then(Value::as_str) {
                    st.live.description = d.to_owned();
                }
            }
            Some(Reply::json(200, "{}"))
        }
        ("PUT", "/playlists/soundcloud%3Aplaylists%3A501/sharing") => {
            if let Ok(v) = serde_json::from_str::<Value>(&hit.body)
                && let Some(s) = v.get("sharing").and_then(Value::as_str)
            {
                let mut st = state().lock().unwrap();
                st.snapshot_stale();
                st.live.sharing = s.to_owned();
            }
            Some(Reply::json(200, "{}"))
        }
        ("GET", "/playlists/soundcloud%3Aplaylists%3A501/tracks") => Some(Reply::json(
            200,
            &json!({ "collection": current_tracks(all), "has_more": false }).to_string(),
        )),
        ("PUT" | "POST" | "DELETE", "/playlists/soundcloud%3Aplaylists%3A501/tracks") => {
            if let Ok(v) = serde_json::from_str::<Value>(&hit.body) {
                let mut st = state().lock().unwrap();
                st.snapshot_stale();
                if let Some(arr) = v
                    .get("order")
                    .or_else(|| v.get("tracks"))
                    .and_then(Value::as_array)
                {
                    let urns: Vec<String> = arr
                        .iter()
                        .filter_map(|x| x.as_str().map(str::to_owned))
                        .collect();
                    if !urns.is_empty() {
                        st.live.urns = Some(urns);
                    }
                } else if let Some(rm) = v.get("remove").and_then(Value::as_str) {
                    let list = st.live.urns.get_or_insert_with(|| {
                        mega_tracks(all)
                            .iter()
                            .filter_map(|t| t["urn"].as_str().map(str::to_owned))
                            .collect()
                    });
                    if let Some(pos) = list.iter().position(|u| u == rm) {
                        list.remove(pos);
                    }
                } else if let Some(add) = v.get("add").and_then(Value::as_str) {
                    let list = st.live.urns.get_or_insert_with(|| {
                        mega_tracks(all)
                            .iter()
                            .filter_map(|t| t["urn"].as_str().map(str::to_owned))
                            .collect()
                    });
                    list.push(add.to_owned());
                }
            }
            Some(Reply::json(200, "{}"))
        }
        ("GET", "/users/soundcloud%3Ausers%3A7") => Some(answer_user(all)),
        ("GET", "/users/soundcloud%3Ausers%3A7/playlists") => {
            let snap = state().lock().unwrap().read(1);
            Some(answer_user_playlists(
                all,
                &snap.title,
                snap.count() as u32,
                &snap.sharing,
            ))
        }
        ("GET", "/albums/alb-1" | "/albums/alb-outrun") => {
            Some(Reply::json(200, &album_outrun_json(all)))
        }
        ("GET", "/artists/11/star") => Some(Reply::json(
            200,
            &json!({ "premium": true, "aura_id": "magma" }).to_string(),
        )),
        ("GET", p) if p.starts_with("/likes/playlists/") => {
            Some(Reply::json(200, r#"{"liked":false}"#))
        }
        ("POST" | "DELETE", p) if p.starts_with("/likes/playlists/") => {
            Some(Reply::json(200, "{}"))
        }
        ("GET", p) if p.starts_with("/me/playlists/with/") => Some(Reply::json(
            200,
            &json!({ "playlists": ["soundcloud:playlists:501"] }).to_string(),
        )),
        _ => None,
    }
}
