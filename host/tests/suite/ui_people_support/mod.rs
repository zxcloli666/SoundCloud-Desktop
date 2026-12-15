use std::sync::{Arc, Mutex};
use std::time::Duration;

use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

use crate::common::Fixture;

#[derive(Default)]
pub struct PeopleServer {
    pub followed: bool,
    pub followers_count: u32,
    pub stale_left: u8,
    pub fail_unfollow_429: bool,
    pub aura_id: Option<String>,
}

fn track(id: u64, year: Option<u32>, date: Option<&str>, plays: u64, wanted: bool) -> Value {
    let mut enr = json!({ "release_year": year, "release_date": date });
    if wanted {
        enr["availability"] = json!("wanted");
    }
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": format!("Track {id}"),
        "duration": 180_000,
        "playback_count": plays,
        "user": { "id": 11, "urn": "soundcloud:users:11", "username": "Kavinsky" },
        "enrichment": enr,
    })
}

pub fn handler(state: Arc<Mutex<PeopleServer>>) -> impl Fn(&Hit) -> Reply + Send + Sync + 'static {
    move |hit: &Hit| {
        let (path, qs) = hit.path.split_once('?').unwrap_or((&hit.path, ""));
        let method = hit.method.as_str();
        match (method, path) {
            ("GET", "/me") => Reply::json(
                200,
                &json!({
                    "id": 7,
                    "urn": "soundcloud:users:7",
                    "username": "loli",
                    "followers_count": 50,
                    "followings_count": 10,
                })
                .to_string(),
            ),
            ("GET", "/me/subscription") => Reply::json(200, r#"{"premium":true}"#),
            ("GET", "/artists/11") => Reply::json(
                200,
                &json!({
                    "id": "11",
                    "name": "Kavinsky",
                    "country": "FR",
                    "bio": "Synthwave at https://scnative.dev with @lorn",
                    "confidence": 0.94,
                    "socials": [{ "kind": "instagram", "url": "https://instagram.com/kavinsky", "source": "mb", "verified": true }],
                    "sc_accounts": [{ "sc_user_id": "11", "role": "main", "source": "cat", "verified": true }],
                    "track_count": 4,
                    "track_count_primary": 3,
                    "track_count_featured": 1,
                    "snippet_count": 32,
                    "album_count": 2,
                    "popular_tracks": [],
                    "related_artists": [{ "id": "12", "name": "Lorn", "country": "US", "weight": 0.9 }]
                })
                .to_string(),
            ),
            ("GET", "/artists/11/star") => {
                Reply::json(200, r#"{"premium":true,"aura_id":"magma"}"#)
            }
            ("GET", "/artists/11/tracks") => Reply::json(
                200,
                &json!({
                    "collection": [
                        track(101, Some(2013), Some("2013-02-25"), 5000, false),
                        track(102, Some(2024), Some("2024-09-01"), 900, false),
                        track(103, Some(2024), Some("2024-11-01"), 0, true),
                    ]
                })
                .to_string(),
            ),
            ("GET", "/artists/11/snippets") => {
                let recent = qs.contains("sort=recent");
                let page = qs
                    .split('&')
                    .find_map(|p| p.strip_prefix("page="))
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                let collection: Vec<Value> = if recent {
                    if page == 0 {
                        vec![
                            track(599, Some(2026), Some("2026-03-10"), 120, false),
                            track(598, Some(2025), Some("2025-11-20"), 450, false),
                        ]
                    } else {
                        Vec::new()
                    }
                } else if page == 0 {
                    (0..30)
                        .map(|i| {
                            track(
                                500 + i as u64,
                                Some(2025),
                                Some("2025-04-12"),
                                1000 - i as u64,
                                false,
                            )
                        })
                        .collect()
                } else if page == 1 {
                    vec![
                        track(530, Some(2024), Some("2024-08-01"), 50, false),
                        track(531, Some(2024), None, 40, false),
                    ]
                } else {
                    Vec::new()
                };
                Reply::json(
                    200,
                    &json!({
                        "collection": collection,
                        "page": page,
                        "page_size": 30,
                    })
                    .to_string(),
                )
            }
            ("GET", "/artists/11/covers") => {
                Reply::json(200, &json!({ "collection": [track(201, Some(2021), None, 400, false)] }).to_string())
            }
            ("GET", "/artists/11/albums") => Reply::json(
                200,
                &json!([
                    { "id": "a1", "title": "Reborn", "type": "album", "release_year": 2022, "role": "primary" },
                    { "id": "a2", "title": "OutRun", "type": "album", "release_year": 2013, "role": "primary" },
                ])
                .to_string(),
            ),
            ("GET", "/recommendations/artist/11") => Reply::json(
                200,
                &json!({
                    "clusters": [
                        { "id": "wave", "track_ids": [301], "tracks": [track(301, Some(2020), None, 2000, false)], "neighbors": [], "cursor": "c2" },
                        { "id": "essence", "track_ids": [302], "tracks": [track(302, Some(2013), None, 8000, false)], "neighbors": [], "cursor": Value::Null }
                    ]
                })
                .to_string(),
            ),
            ("GET", "/users/soundcloud%3Ausers%3A11") => {
                let mut st = state.lock().unwrap();
                let count = if st.stale_left > 0 {
                    st.stale_left -= 1;
                    st.followers_count.saturating_sub(1)
                } else {
                    st.followers_count
                };
                Reply::json(
                    200,
                    &json!({
                        "id": 11,
                        "urn": "soundcloud:users:11",
                        "username": "Kavinsky",
                        "description": "Visit https://scnative.dev @lorn",
                        "verified": true,
                        "plan": "Pro Unlimited",
                        "city": "Paris",
                        "country_code": "FR",
                        "followers_count": count,
                        "followings_count": 15,
                        "track_count": 3,
                        "playlist_count": 1,
                        "public_favorites_count": 2
                    })
                    .to_string(),
                )
            }
            ("GET", "/users/soundcloud%3Ausers%3A11/web-profiles") => Reply::json(
                200,
                &json!([{ "id": 1, "kind": "web-profile", "service": "instagram", "title": "@kavinsky", "url": "https://instagram.com/kavinsky" }]).to_string(),
            ),
            ("GET", "/users/soundcloud%3Ausers%3A11/subscription") => {
                Reply::json(200, r#"{"premium":true,"starSince":1760000000}"#)
            }
            ("GET", "/users/soundcloud%3Ausers%3A11/aura") => {
                let st = state.lock().unwrap();
                Reply::json(
                    200,
                    &json!({ "aura_id": st.aura_id.clone().unwrap_or_else(|| "magma".into()), "custom_hex": Value::Null }).to_string(),
                )
            }
            ("GET", "/users/soundcloud%3Ausers%3A7/followings/soundcloud%3Ausers%3A11") => {
                let on = state.lock().unwrap().followed;
                Reply::json(200, if on { "true" } else { "false" })
            }
            ("PUT", "/me/followings/soundcloud%3Ausers%3A11") => {
                let mut st = state.lock().unwrap();
                st.followed = true;
                st.followers_count += 1;
                st.stale_left = 2;
                Reply::json(200, "{}")
            }
            ("DELETE", "/me/followings/soundcloud%3Ausers%3A11") => {
                let mut st = state.lock().unwrap();
                if st.fail_unfollow_429 {
                    return Reply::json(429, r#"{"error":"Rate Limit Exceeded"}"#);
                }
                st.followed = false;
                st.followers_count = st.followers_count.saturating_sub(1);
                Reply::json(200, "{}")
            }
            ("GET", "/users/soundcloud%3Ausers%3A11/tracks") => Reply::json(
                200,
                &json!({
                    "collection": [
                        track(401, Some(2020), None, 200, false),
                        track(402, Some(2022), None, 9000, false),
                    ],
                    "has_more": false
                })
                .to_string(),
            ),
            ("GET", "/users/soundcloud%3Ausers%3A11/followers") => {
                let page: usize = qs
                    .split('&')
                    .find_map(|p| p.strip_prefix("page="))
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                let base = page * 2;
                let items: Vec<Value> = (0..2)
                    .map(|i| {
                        let uid = 500 + base + i;
                        json!({ "id": uid, "urn": format!("soundcloud:users:{uid}"), "username": format!("Fan {uid}"), "followers_count": 10 })
                    })
                    .collect();
                Reply::json(
                    200,
                    &json!({ "collection": items, "has_more": page == 0, "total": 4 }).to_string(),
                )
            }
            ("GET", "/users/soundcloud%3Ausers%3A404") => {
                Reply::json(404, r#"{"error":"not_found"}"#)
            }
            ("GET", "/users/soundcloud%3Ausers%3A403") => {
                Reply::json(403, r#"{"error":"private"}"#)
            }
            ("PUT", p) if p.starts_with("/blocked-artists/") => Reply::json(
                200,
                &json!({
                    "kind": "artist",
                    "id": "11",
                    "name": "Kavinsky",
                    "sc_user_ids": ["11"]
                })
                .to_string(),
            ),
            ("DELETE", p) if p.starts_with("/blocked-artists/") => Reply::json(200, "{}"),
            _ => Reply::json(200, "{}"),
        }
    }
}

pub async fn wait_slice(
    fixture: &Fixture,
    label: &str,
    key: &str,
    pred: impl Fn(&Value) -> bool,
) -> Value {
    for _ in 0..160 {
        if let Some(slice) = fixture.host.app().store().get(key)
            && pred(&slice.value)
        {
            return (*slice.value).clone();
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let got = fixture
        .host
        .app()
        .store()
        .get(key)
        .map(|s| s.value.to_string())
        .unwrap_or_else(|| "<missing>".into());
    panic!("timed out waiting for {label} ({key}), got: {got}");
}
