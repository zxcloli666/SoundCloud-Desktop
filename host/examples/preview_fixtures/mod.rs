pub mod appearance;
pub mod chat;
mod chat_data;
mod chat_media;
mod chat_origin;
mod chat_origin_routes;
mod chat_payloads;
mod chat_room_data;
mod chat_saved;
mod chat_storage;
mod chat_storage_rows;
mod chat_thread_conv1;
mod chat_thread_data;
mod chat_thread_embeds;
mod chat_thread_lounge;
mod collection;
mod collection_album;
pub mod discover;
mod discover_moments;
mod home;
mod home_tracks;
pub mod import;
mod import_seed;
mod library;
pub mod library_bits;
pub mod loading;
pub mod login;
mod media;
pub mod news;
mod offline;
mod offline_local;
pub mod people;
mod people_data;
mod people_user;
pub mod queue;
pub mod rpc;
pub mod search;
mod search_entities;
mod search_tracks;
mod seeds;
pub mod settings;
pub mod sound;
pub mod star;
mod star_data;
mod stats;
pub mod themes;
pub mod together;
mod together_data;
pub mod track;
mod track_data;
mod updater;
pub mod voice;
mod voice_settings;
mod voice_settings_data;
mod voice_states;

use std::fs;
use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use sc_api::testing::{Hit, Reply};
use serde_json::json;

pub use seeds::{bulk_entries, tracks};

pub const SESSION_TOKEN: &str = "preview-session-token";

pub fn seed_profile(root: &Path) {
    let settings = json!({ "state": { "language": "ru", "streamQuality": "hq" }, "version": 27 });
    let auth = json!({ "state": { "sessionId": SESSION_TOKEN }, "version": 0 });
    fs::write(root.join("sc-settings.json"), settings.to_string()).unwrap();
    if !login::logged_out() {
        fs::write(root.join("sc-auth.json"), auth.to_string()).unwrap();
    }
    login::seed_netcheck(root);
    let images_dir = root.join("images");
    seeds::seed_covers(&images_dir);
    home::seed_extra_covers(&images_dir);
    offline::seed_profile(root, &tracks());
    import::seed_import_profile(root);
    appearance::seed_profile(root);
    library_bits::seed_profile(root);
    loading::seed_profile(root);
}

pub fn answer(hit: &Hit) -> Reply {
    if let Some(target) = hit.header("x-target") {
        if let Ok(raw) = BASE64.decode(target.as_bytes())
            && let Ok(url) = String::from_utf8(raw)
        {
            if url.contains("wave.sndcdn.com") && url.ends_with(".json") {
                return Reply::json(200, &media::waveform_json(&url));
            }
            if let Some(reply) = appearance::answer_relay(&url) {
                return reply;
            }
        }
        return Reply::json(502, "{}");
    }
    let path = hit.path.split('?').next().unwrap_or("");
    if path.starts_with("/x-target/") {
        return Reply::json(502, "{}");
    }
    if let Some(reply) = login::answer_login(hit) {
        return reply;
    }
    match path {
        "/me" => Reply::json(
            200,
            &json!({
                "id": 7,
                "urn": "soundcloud:users:7",
                "username": "loli",
                "full_name": "Loli",
                "avatar_url": seeds::cover_url("nightcall"),
                "public_favorites_count": 2000,
                "playlist_count": 4,
                "followings_count": 10,
            })
            .to_string(),
        ),
        "/me/subscription" => {
            if star::is_premium_mode() && !library_bits::limit_mode() {
                Reply::json(200, r#"{"premium":true}"#)
            } else {
                Reply::json(200, r#"{"premium":false}"#)
            }
        }
        p if p.starts_with("/api/") => {
            star::answer_star(hit).unwrap_or_else(|| Reply::json(404, "{}"))
        }
        "/me/mobile" => Reply::json(
            200,
            &json!({
                "available": true,
                "linked": true,
                "status": "active",
                "plan": "high_tier",
                "planSeenAt": "2026-12-01T10:00:00Z",
                "uqOptIn": true,
            })
            .to_string(),
        ),
        "/me/sync" => import::answer_sync(),
        p if p.starts_with("/tracks/") && p.ends_with("/stream") => {
            let id = p.trim_start_matches("/tracks/").trim_end_matches("/stream");
            let location = loading::stream_location(id).unwrap_or_else(|| format!("/audio/{id}"));
            Reply::json(307, "").header("location", &location)
        }
        p if p.starts_with("/audio/") => seeds::audio_reply(p.trim_start_matches("/audio/")),
        _ => {
            if let Some(reply) = together::answer_together(hit) {
                return reply;
            }
            chat::answer_chat(hit)
                .or_else(|| voice::answer_voice(hit))
                .or_else(|| import::answer_import(hit))
                .or_else(|| home::answer_home(hit, &tracks()))
                .unwrap_or_else(|| Reply::json(200, "{}"))
        }
    }
}
