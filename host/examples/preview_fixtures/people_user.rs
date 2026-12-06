use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use sc_api::testing::Reply;
use serde_json::{Value, json};

use super::people_data::{TOTAL_FOLLOWERS, artist_tracks_json, cover, followers_page_json};

#[derive(Default)]
pub struct FollowState {
    pub followed: HashMap<String, bool>,
    pub stale_count: HashMap<String, (u32, u8)>,
    pub live_count: HashMap<String, u32>,
    pub aura_id: Option<String>,
    pub custom_hex: Option<String>,
}

pub fn state() -> &'static Mutex<FollowState> {
    static STATE: OnceLock<Mutex<FollowState>> = OnceLock::new();
    STATE.get_or_init(|| {
        let mut st = FollowState {
            aura_id: Some("aurora".into()),
            ..Default::default()
        };
        st.live_count.insert("soundcloud:users:11".into(), 184_200);
        st.live_count.insert("soundcloud:users:12".into(), 92_450);
        st.live_count.insert("soundcloud:users:7".into(), 4_280);
        st.live_count.insert("soundcloud:users:429".into(), 8_120);
        Mutex::new(st)
    })
}

pub fn decode_urn(raw: &str) -> String {
    raw.replace("%3A", ":").replace("%3a", ":")
}

pub fn query_val<'a>(qs: &'a str, key: &str) -> Option<&'a str> {
    qs.split('&')
        .find_map(|part| part.strip_prefix(&format!("{key}=")))
}

fn query_num(qs: &str, key: &str) -> Option<usize> {
    query_val(qs, key).and_then(|v| v.parse().ok())
}

pub fn answer_user_route(path: &str, qs: &str, all: &[Value]) -> Option<Reply> {
    let rest = path.trim_start_matches("/users/");
    if let Some((_, target_raw)) = rest.split_once("/followings/") {
        let target = decode_urn(target_raw);
        let followed = state()
            .lock()
            .unwrap()
            .followed
            .get(&target)
            .copied()
            .unwrap_or(false);
        return Some(Reply::json(200, if followed { "true" } else { "false" }));
    }

    let (urn_raw, tail) = rest.split_once('/').unwrap_or((rest, ""));
    let urn = decode_urn(urn_raw);

    if tail == "web-profiles" {
        if urn == "soundcloud:users:empty" {
            return Some(Reply::json(200, "[]"));
        }
        return Some(Reply::json(
            200,
            &json!([
                { "id": 1, "kind": "web-profile", "service": "instagram", "title": "@kavinsky", "url": "https://instagram.com/kavinsky" },
                { "id": 2, "kind": "web-profile", "service": "youtube", "title": "Kavinsky Official", "url": "https://youtube.com/@kavinsky" },
                { "id": 3, "kind": "web-profile", "service": "personal", "title": "scnative.dev", "url": "https://scnative.dev" }
            ])
            .to_string(),
        ));
    }
    if tail == "subscription" {
        let body = if urn == "soundcloud:users:11" || urn == "soundcloud:users:7" {
            json!({ "premium": true, "starSince": 1_760_000_000i64 })
        } else {
            json!({ "premium": false })
        };
        return Some(Reply::json(200, &body.to_string()));
    }
    if tail == "aura" {
        if urn == "soundcloud:users:7" {
            let st = state().lock().unwrap();
            return Some(Reply::json(
                200,
                &json!({ "aura_id": st.aura_id, "custom_hex": st.custom_hex }).to_string(),
            ));
        }
        return Some(Reply::json(
            200,
            &json!({ "aura_id": "magma", "custom_hex": Value::Null }).to_string(),
        ));
    }

    if urn == "soundcloud:users:404" {
        return Some(Reply::json(404, r#"{"error":"user_not_found"}"#));
    }
    if urn == "soundcloud:users:403" {
        return Some(Reply::json(403, r#"{"error":"private_profile"}"#));
    }
    if urn == "soundcloud:users:500" {
        return Some(Reply::json(500, r#"{"error":"upstream_failed"}"#));
    }

    match tail {
        "" => Some(Reply::json(200, &user_profile_json(&urn).to_string())),
        "tracks" => {
            if urn == "soundcloud:users:empty" {
                return Some(Reply::json(200, r#"{"collection":[],"has_more":false}"#));
            }
            let items = artist_tracks_json("11", "primary", "popular", all)["collection"].clone();
            Some(Reply::json(
                200,
                &json!({ "collection": items, "has_more": false }).to_string(),
            ))
        }
        "likes/tracks" => {
            if urn == "soundcloud:users:empty" {
                return Some(Reply::json(200, r#"{"collection":[],"has_more":false}"#));
            }
            if urn == "soundcloud:users:12" {
                return Some(Reply::json(403, r#"{"error":"private_likes"}"#));
            }
            Some(Reply::json(
                200,
                &json!({ "collection": all, "has_more": false }).to_string(),
            ))
        }
        "playlists" => {
            if urn == "soundcloud:users:7" {
                return None;
            }
            if urn == "soundcloud:users:empty" {
                return Some(Reply::json(200, r#"{"collection":[],"has_more":false}"#));
            }
            let items = user_playlists_items(all, &urn, "Kavinsky");
            Some(Reply::json(
                200,
                &json!({ "collection": items, "has_more": false }).to_string(),
            ))
        }
        "followers" => {
            if urn == "soundcloud:users:empty" {
                return Some(Reply::json(200, r#"{"collection":[],"has_more":false}"#));
            }
            let page = query_num(qs, "page").unwrap_or(0);
            let limit = query_num(qs, "limit").unwrap_or(30);
            Some(Reply::json(
                200,
                &followers_page_json(page, limit).to_string(),
            ))
        }
        "followings" => {
            if urn == "soundcloud:users:empty" {
                return Some(Reply::json(200, r#"{"collection":[],"has_more":false}"#));
            }
            let items: Vec<Value> = (0..18)
                .map(|i| {
                    let uid = 30_000 + i as u64;
                    json!({
                        "id": uid,
                        "urn": format!("soundcloud:users:{uid}"),
                        "username": format!("Synth Friend {:02}", i + 1),
                        "avatar_url": cover(i),
                        "followers_count": 320 + i as u32 * 410,
                    })
                })
                .collect();
            Some(Reply::json(
                200,
                &json!({ "collection": items, "has_more": false }).to_string(),
            ))
        }
        _ => None,
    }
}

fn user_profile_json(urn: &str) -> Value {
    let followers = {
        let mut st = state().lock().unwrap();
        if let Some((stale, left)) = st.stale_count.get_mut(urn)
            && *left > 0
        {
            *left -= 1;
            *stale
        } else {
            *st.live_count.get(urn).unwrap_or(&(TOTAL_FOLLOWERS as u32))
        }
    };
    if urn == "soundcloud:users:empty" {
        return json!({
            "id": 999,
            "urn": urn,
            "username": "new_listener",
            "followers_count": 0,
            "followings_count": 0,
            "track_count": 0,
            "playlist_count": 0,
            "public_favorites_count": 0
        });
    }
    if urn == "soundcloud:users:7" {
        return json!({
            "id": 7,
            "urn": "soundcloud:users:7",
            "username": "loli",
            "full_name": "Loli",
            "description": "Curating late-night synthwave and ambient crates. Links at https://scnative.dev and friends with @kavinsky.",
            "avatar_url": cover(0),
            "banner_url": cover(3),
            "permalink_url": "https://soundcloud.com/loli",
            "verified": true,
            "plan": "Pro Unlimited",
            "city": "Moscow",
            "country_code": "RU",
            "created_at": "2019/04/12 10:00:00 +0000",
            "followers_count": followers,
            "followings_count": 18,
            "track_count": 36,
            "playlist_count": 4,
            "public_favorites_count": 2000
        });
    }
    let id_num: i64 = urn
        .rsplit(':')
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(11);
    let username = match id_num {
        11 => "Kavinsky",
        12 => "Lorn",
        13 => "Burial",
        14 => "HOME",
        15 => "Clams Casino",
        429 => "Rate Limited Artist",
        _ => "Night Creator",
    };
    let avatar_idx = match id_num {
        12 => 1,
        13 => 2,
        14 => 3,
        15 => 4,
        _ => 0,
    };
    json!({
        "id": id_num,
        "urn": urn,
        "username": username,
        "full_name": if id_num == 11 { "Vincent Belorgey" } else { username },
        "description": "Midnight analog synths, cinema scores and neon tape experiments. Tour archive: https://scnative.dev/kavinsky — collabs with @lorn and @seba.",
        "avatar_url": cover(avatar_idx),
        "banner_url": cover(3),
        "permalink_url": format!("https://soundcloud.com/{}", username.to_lowercase()),
        "verified": true,
        "plan": "Pro Unlimited",
        "city": "Paris",
        "country_code": "FR",
        "created_at": "2012/09/18 14:20:00 +0000",
        "followers_count": followers,
        "followings_count": 18,
        "track_count": 42,
        "playlist_count": 6,
        "public_favorites_count": 154
    })
}

pub fn user_playlists_items(all: &[Value], urn: &str, username: &str) -> Vec<Value> {
    [
        (601u64, "OutRun Deluxe", 0usize, 14u32),
        (602, "Midnight Cinema", 1, 22),
        (603, "Analog Archives", 2, 19),
        (604, "Highway Tapes", 3, 27),
        (605, "Nocturne Club", 4, 16),
        (606, "Late Rehearsal", 0, 11),
    ]
    .into_iter()
    .map(|(id, title, cidx, count)| {
        let tr = &all[cidx % all.len().max(1)];
        json!({
            "id": id,
            "urn": format!("soundcloud:playlists:{id}"),
            "title": title,
            "artwork_url": tr["artwork_url"],
            "track_count": count,
            "sharing": "public",
            "user": { "id": 11, "urn": urn, "username": username }
        })
    })
    .collect()
}
