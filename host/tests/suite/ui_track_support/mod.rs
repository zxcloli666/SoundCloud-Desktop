use std::sync::{Arc, Mutex};

use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

use crate::common::{self, eventually};

#[derive(Default)]
pub struct ServerState {
    pub stale_after_put: bool,
    pub title: String,
    pub sharing: String,
    pub posted: Vec<Value>,
}

pub fn make_track(id: u64, title: &str, user_id: u64, username: &str, locked: bool) -> Value {
    let mut v = json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": 214_000,
        "full_duration": 214_000,
        "genre": "Synthwave",
        "tag_list": "\"night drive\" synthwave retro synthwave",
        "description": "Recorded live at 0:42 with analog tape",
        "release_year": 2025,
        "language": "en",
        "sharing": "public",
        "playback_count": 42_100,
        "favoritings_count": 2_100,
        "reposts_count": 320,
        "comment_count": 2,
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-t500x500.jpg"),
        "permalink_url": format!("https://soundcloud.com/{username}/track-{id}"),
        "waveform_url": format!("https://wave.sndcdn.com/track-{id}.png"),
        "publisher_metadata": { "isrc": "US-SCD-25-00101" },
        "user": {
            "id": user_id,
            "urn": format!("soundcloud:users:{user_id}"),
            "username": username,
            "followers_count": 1200,
            "track_count": 14
        },
        "enrichment": {
            "state": "enriched",
            "confidence": 0.96,
            "upload_kind": "official",
            "primary_artist": {
                "id": format!("art-{user_id}"),
                "name": username
            },
            "album": {
                "id": "alb-9",
                "title": "Neon Rooms",
                "year": 2025
            }
        }
    });
    if locked {
        v["policy"] = json!("SNIP");
        v["access"] = json!("preview");
    }
    v
}

pub fn make_comment(id: i64, body: &str, ts: Option<u32>) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:comments:{id}"),
        "body": body,
        "created_at": "2026-12-01T12:00:00Z",
        "timestamp": ts,
        "track_id": 701,
        "user": {
            "id": 7,
            "urn": "soundcloud:users:7",
            "username": "fixture"
        }
    })
}

pub fn handler(state: Arc<Mutex<ServerState>>) -> impl Fn(&Hit) -> Reply + Send + Sync + 'static {
    move |hit: &Hit| {
        if hit.header("x-target").is_some() {
            let samples: Vec<u32> = (0..120).map(|i| 40 + (i * 17) % 100).collect();
            return Reply::json(
                200,
                &json!({ "width": 120, "height": 140, "samples": samples }).to_string(),
            );
        }
        let path = hit.path.split('?').next().unwrap_or(&hit.path);
        let query = hit.path.split_once('?').map(|(_, q)| q).unwrap_or("");
        let body = match (hit.method.as_str(), path) {
            ("GET", "/me") => return Reply::json(200, common::USER),
            ("GET", "/me/subscription") => json!({ "premium": true }),
            ("GET", "/me/mobile") => json!({
                "available": true,
                "linked": true,
                "status": "active"
            }),
            ("GET", "/tracks/soundcloud%3Atracks%3A701") => {
                let st = state.lock().unwrap();
                let mut t = make_track(701, &st.title, 7, "fixture", false);
                t["sharing"] = json!(st.sharing);
                t
            }
            ("GET", "/tracks/soundcloud%3Atracks%3A702") => {
                make_track(702, "Locked Snip", 9, "other", true)
            }
            ("PUT", "/tracks/soundcloud%3Atracks%3A701") => {
                let mut st = state.lock().unwrap();
                if !st.stale_after_put
                    && let Ok(v) = serde_json::from_str::<Value>(&hit.body)
                    && let Some(title) = v.pointer("/track/title").and_then(Value::as_str)
                {
                    st.title = title.to_owned();
                }
                json!({})
            }
            ("PUT", "/tracks/soundcloud%3Atracks%3A701/sharing") => json!({}),
            ("GET", "/tracks/soundcloud%3Atracks%3A701/comments") => {
                let page_num: usize = query
                    .split('&')
                    .find_map(|p| p.strip_prefix("page="))
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                if page_num == 0 {
                    let mut col = state.lock().unwrap().posted.clone();
                    col.push(make_comment(1, "Opening drop at 0:32", Some(32_000)));
                    col.push(make_comment(2, "Bassline hits hard", Some(90_000)));
                    json!({ "collection": col, "has_more": true })
                } else {
                    json!({
                        "collection": [make_comment(3, "Page 2 voice", Some(120_000))],
                        "has_more": false
                    })
                }
            }
            ("POST", "/tracks/soundcloud%3Atracks%3A701/comments") => {
                let v: Value = serde_json::from_str(&hit.body).unwrap_or_default();
                let text = v
                    .pointer("/comment/body")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let ts = v
                    .pointer("/comment/timestamp")
                    .and_then(Value::as_u64)
                    .filter(|&n| n > 0)
                    .map(|n| n as u32);
                let c = make_comment(50, text, ts);
                state.lock().unwrap().posted.insert(0, c.clone());
                c
            }
            ("DELETE", p) if p.starts_with("/comments/") => json!({}),
            ("GET", "/tracks/soundcloud%3Atracks%3A701/comments/likes") => json!({
                "comments": [{ "urn": "soundcloud:comments:1", "liked": false, "count": 4 }]
            }),
            ("PUT", p) | ("DELETE", p) if p.starts_with("/comments/") && p.ends_with("/like") => {
                json!({})
            }
            ("GET", "/tracks/reactions/values") => json!([
                { "valueUrn": "sc:interactiontypevalue:1f525", "emoji": "\u{1F525}" },
                { "valueUrn": "sc:interactiontypevalue:1f44f", "emoji": "\u{1F44F}" }
            ]),
            ("GET", "/tracks/soundcloud%3Atracks%3A701/reactions") => json!({
                "moments": [{
                    "second": 30,
                    "total": 5,
                    "counts": [{ "valueUrn": "sc:interactiontypevalue:1f525", "count": 5, "emoji": "\u{1F525}" }],
                    "own": null
                }]
            }),
            ("PUT", p) | ("DELETE", p) if p.contains("/reactions/") => json!({}),
            ("GET", "/tracks/soundcloud%3Atracks%3A701/favoriters") => json!({
                "collection": [
                    { "id": 21, "urn": "soundcloud:users:21", "username": "mira" },
                    { "id": 22, "urn": "soundcloud:users:22", "username": "sol" }
                ],
                "has_more": false
            }),
            ("GET", "/tracks/soundcloud%3Atracks%3A701/related") => json!({
                "collection": [
                    make_track(710, "Related One", 10, "rel1", false),
                    make_track(711, "Related Two", 11, "rel2", false)
                ]
            }),
            ("GET", "/recommendations/similar/soundcloud%3Atracks%3A701") => json!({
                "clusters": [
                    {
                        "id": "wave",
                        "track_ids": [720, 721],
                        "tracks": [
                            make_track(720, "Wave A", 20, "wa", false),
                            make_track(721, "Wave B", 21, "wb", false)
                        ]
                    },
                    {
                        "id": "fans_also",
                        "track_ids": [722, 723],
                        "tracks": [
                            make_track(722, "Fans A", 22, "fa", false),
                            make_track(723, "Fans B", 23, "fb", false)
                        ]
                    },
                    {
                        "id": "featured_with",
                        "track_ids": [724],
                        "tracks": [make_track(724, "Feat A", 24, "feat", false)],
                        "neighbors": [{
                            "artist_id": "art-24",
                            "artist_name": "Feat Artist",
                            "avatar_url": null,
                            "track_id": 724
                        }]
                    }
                ]
            }),
            ("GET", "/artists/art-24/tracks") => json!({
                "collection": [
                    make_track(724, "Feat A", 24, "feat", false),
                    make_track(725, "Feat Top 2", 24, "feat", false)
                ]
            }),
            ("GET", "/lyrics/soundcloud%3Atracks%3A701") => json!({
                "status": "found",
                "source": "lrclib",
                "syncedLrc": "[00:05.00] First neon line\n[00:12.00] Second midnight line"
            }),
            ("GET", "/me/playlists/with/soundcloud%3Atracks%3A701") => json!({ "playlists": [] }),
            ("GET", "/likes/tracks/soundcloud%3Atracks%3A701") => json!({ "liked": false }),
            ("POST", "/likes/tracks/soundcloud%3Atracks%3A701")
            | ("DELETE", "/likes/tracks/soundcloud%3Atracks%3A701") => json!({}),
            ("POST", "/superlikes/soundcloud%3Atracks%3A701")
            | ("DELETE", "/superlikes/soundcloud%3Atracks%3A701") => {
                json!({ "used": 1, "limit": 5 })
            }
            ("GET", p) if p.starts_with("/tracks/") && p.ends_with("/stream") => {
                return common::answer(hit);
            }
            ("GET", "/audio/1") => return common::answer(hit),
            _ => json!({}),
        };
        Reply::json(200, &body.to_string())
    }
}

pub async fn wait_slice(
    fixture: &common::Fixture,
    label: &str,
    key: &'static str,
    pred: impl Fn(&Value) -> bool + Copy,
) -> Value {
    eventually(label, || {
        let store = fixture.host.app().store().clone();
        async move { store.get(key).is_some_and(|v| pred(&v.value)) }
    })
    .await;
    (*fixture.host.app().store().get(key).unwrap().value).clone()
}

pub async fn start_wave_from_menu(fixture: &common::Fixture, cookie: &str, seed: &str) {
    fixture
        .rpc(
            cookie,
            "ui.menu_open_track",
            json!({ "urn": seed, "surface": "track", "x": 20, "y": 20 }),
        )
        .await;
    wait_slice(fixture, "wave action", scd_host::UI_CONTEXT_MENU_KEY, |v| {
        v["groups"].as_array().is_some_and(|groups| {
            groups.iter().any(|g| {
                g["items"]
                    .as_array()
                    .is_some_and(|items| items.iter().any(|i| i["id"] == "similar_wave"))
            })
        })
    })
    .await;
    fixture
        .rpc(cookie, "ui.menu_run", json!({ "id": "similar_wave" }))
        .await;
}
