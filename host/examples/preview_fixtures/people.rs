use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

use super::people_data::{
    artist_albums_json, artist_detail_json, artist_tracks_json, artist_wave_json,
};
use super::people_user::{answer_user_route, decode_urn, query_val, state, user_playlists_items};

pub fn answer_people(hit: &Hit, all: &[Value]) -> Option<Reply> {
    let (path, qs) = hit.path.split_once('?').unwrap_or((&hit.path, ""));
    let method = hit.method.as_str();

    if method == "PUT" && path == "/me/aura" {
        if let Ok(v) = serde_json::from_str::<Value>(&hit.body) {
            let mut st = state().lock().unwrap();
            st.aura_id = v.get("aura_id").and_then(Value::as_str).map(str::to_owned);
            st.custom_hex = v
                .get("custom_hex")
                .and_then(Value::as_str)
                .map(str::to_owned);
            return Some(Reply::json(
                200,
                &json!({ "aura_id": st.aura_id, "custom_hex": st.custom_hex }).to_string(),
            ));
        }
        return Some(Reply::json(200, "{}"));
    }

    if path.starts_with("/blocked-artists/") {
        if method == "PUT" {
            let v: Value = serde_json::from_str(&hit.body).unwrap_or_default();
            let parts: Vec<&str> = path
                .trim_start_matches("/blocked-artists/")
                .split('/')
                .collect();
            let kind = parts.first().copied().unwrap_or("artist");
            let id = decode_urn(parts.get(1).copied().unwrap_or("11"));
            return Some(Reply::json(
                200,
                &json!({
                    "kind": kind,
                    "id": id,
                    "name": v.get("name").and_then(Value::as_str).unwrap_or("Artist"),
                    "avatar_url": v.get("avatar_url").cloned().unwrap_or(Value::Null),
                    "sc_user_ids": v.get("sc_user_ids").cloned().unwrap_or_else(|| json!([])),
                    "created_at": "2026-12-06T10:00:00Z"
                })
                .to_string(),
            ));
        }
        if method == "DELETE" {
            return Some(Reply::json(200, "{}"));
        }
    }

    if path.starts_with("/me/followings/") && (method == "PUT" || method == "DELETE") {
        let target = decode_urn(path.trim_start_matches("/me/followings/"));
        if target == "soundcloud:users:429" {
            return Some(Reply::json(429, r#"{"error":"Rate Limit Exceeded"}"#));
        }
        let on = method == "PUT";
        let mut st = state().lock().unwrap();
        let prev = *st.live_count.entry(target.clone()).or_insert(1_200);
        st.stale_count.insert(target.clone(), (prev, 2));
        let next = if on {
            prev.saturating_add(1)
        } else {
            prev.saturating_sub(1)
        };
        st.live_count.insert(target.clone(), next);
        st.followed.insert(target, on);
        return Some(Reply::json(200, "{}"));
    }

    if method == "GET" && path.starts_with("/recommendations/artist/") {
        let id = path.trim_start_matches("/recommendations/artist/");
        return Some(Reply::json(200, &artist_wave_json(id, all).to_string()));
    }

    if method == "GET" && path.starts_with("/artists/") {
        let rest = path.trim_start_matches("/artists/");
        if let Some(id) = rest.strip_suffix("/star") {
            let body = if id == "11" {
                json!({ "premium": true, "aura_id": "magma" })
            } else {
                json!({ "premium": false })
            };
            return Some(Reply::json(200, &body.to_string()));
        }
        if let Some(id) = rest.strip_suffix("/tracks") {
            let role = query_val(qs, "role").unwrap_or("primary");
            let sort = query_val(qs, "sort").unwrap_or("popular");
            return Some(Reply::json(
                200,
                &artist_tracks_json(id, role, sort, all).to_string(),
            ));
        }
        if let Some(id) = rest.strip_suffix("/covers") {
            if id == "empty" {
                return Some(Reply::json(200, r#"{"collection":[]}"#));
            }
            let covers: Vec<Value> = all.iter().skip(2).take(5).cloned().collect();
            return Some(Reply::json(
                200,
                &json!({ "collection": covers }).to_string(),
            ));
        }
        if let Some(id) = rest.strip_suffix("/albums") {
            return Some(Reply::json(200, &artist_albums_json(id).to_string()));
        }
        if !rest.contains('/') {
            if rest == "404" {
                return Some(Reply::json(404, r#"{"error":"not_found"}"#));
            }
            if rest == "500" {
                return Some(Reply::json(500, r#"{"error":"upstream_failed"}"#));
            }
            return Some(Reply::json(200, &artist_detail_json(rest, all).to_string()));
        }
    }

    if method == "GET" && path.starts_with("/users/") {
        return answer_user_route(path, qs, all);
    }

    if method == "GET" && path == "/search/db/tracks" && query_val(qs, "user_urn").is_some() {
        let q = query_val(qs, "q").unwrap_or("").to_lowercase();
        let matched: Vec<Value> = all
            .iter()
            .filter(|t| {
                t["title"]
                    .as_str()
                    .is_some_and(|s| s.to_lowercase().contains(&q))
                    || q.len() <= 2
            })
            .cloned()
            .collect();
        return Some(Reply::json(
            200,
            &json!({ "collection": matched, "has_more": false }).to_string(),
        ));
    }

    if method == "GET" && path == "/search/db/playlists" && query_val(qs, "user_urn").is_some() {
        let matched = user_playlists_items(all, "soundcloud:users:11", "Kavinsky");
        return Some(Reply::json(
            200,
            &json!({ "collection": matched, "has_more": false }).to_string(),
        ));
    }

    None
}
