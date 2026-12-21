use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use sc_api::testing::{Gate, Hit, Reply, Server, endpoints};
use sc_auth::Auth;
use sc_library::{Library, UploadPhase};
use scd_dialogs::DialogsConfig;
use scd_host::UI_TOASTS_KEY;
use serde_json::{Value, json};

use crate::common::{Fixture, USER, eventually, legacy_files, picking, start_custom};

fn import_api_reply(hit: &Hit, upload_gate: Option<&Gate>, upload_hits: &AtomicUsize) -> Reply {
    let path = hit.path.split('?').next().unwrap_or("");
    match (hit.method.as_str(), path) {
        ("GET", "/me") => Reply::json(200, USER),
        ("GET", "/me/subscription") => Reply::json(200, r#"{"premium":true}"#),
        ("GET", "/me/playlists") => Reply::json(
            200,
            &json!({
                "collection": [
                    {
                        "id": 501,
                        "urn": "soundcloud:playlists:501",
                        "title": "Night Drive",
                        "track_count": 12,
                        "sharing": "public",
                        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" }
                    },
                    {
                        "id": 502,
                        "urn": "soundcloud:playlists:502",
                        "title": "Daylight",
                        "track_count": 7,
                        "sharing": "public",
                        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" }
                    }
                ],
                "has_more": false
            })
            .to_string(),
        ),
        ("POST", "/tracks/match") => Reply::json(
            200,
            &json!({ "results": [{ "urn": "soundcloud:tracks:101" }] }).to_string(),
        ),
        ("GET", "/tracks") => Reply::json(
            200,
            &json!({
                "collection": [{
                    "id": 101,
                    "urn": "soundcloud:tracks:101",
                    "title": "Nightcall",
                    "duration": 258_000,
                    "user": { "id": 11, "urn": "soundcloud:users:11", "username": "Kavinsky" }
                }]
            })
            .to_string(),
        ),
        ("POST", "/tracks/upload") => {
            let reply = Reply::json(200, r#"{"urn":"soundcloud:tracks:99"}"#);
            match upload_gate {
                Some(gate) => {
                    let n = upload_hits.fetch_add(1, Ordering::Relaxed);
                    if n < 2 {
                        reply.after(Duration::from_secs(600))
                    } else {
                        reply.until(gate)
                    }
                }
                None => reply,
            }
        }
        _ => Reply::json(200, "{}"),
    }
}

pub async fn start_import_fixture(upload_gate: Option<Gate>) -> (Fixture, Server) {
    let gate = upload_gate.map(Arc::new);
    let upload_hits = Arc::new(AtomicUsize::new(0));
    let api = Server::start(move |hit| import_api_reply(hit, gate.as_deref(), &upload_hits)).await;
    let api_base = api.base.clone();
    let audio_box = Arc::new(std::sync::Mutex::new(PathBuf::new()));
    let audio_fill = Arc::clone(&audio_box);
    let fixture = start_custom(
        move |dir| {
            legacy_files(dir);
            let audio = dir.join("hidden_song.wav");
            std::fs::write(&audio, "a".repeat(256 * 1024)).unwrap();
            *audio_fill.lock().unwrap() = audio;
        },
        move |setup| {
            let audio = audio_box.lock().unwrap().clone();
            setup.api = endpoints(&api_base, &api_base, &api_base);
            setup.dialogs = DialogsConfig::with_runner(picking(vec![audio]));
        },
    )
    .await;
    eventually("signed in", || {
        let auth = fixture.host.app().state::<Auth>().clone();
        async move { auth.logged_in() }
    })
    .await;
    (fixture, api)
}

pub async fn start_picked_upload(fixture: &Fixture, cookie: &str, title: &str) -> String {
    fixture
        .rpc(cookie, "library.upload_audio_pick", json!({}))
        .await;
    fixture
        .rpc(cookie, "library.upload_start", json!({ "title": title }))
        .await
        .as_str()
        .unwrap()
        .to_owned()
}

pub async fn wait_upload_phase(fixture: &Fixture, id: &str, expected: UploadPhase) {
    eventually("upload phase", || {
        let lib = fixture.host.app().state::<Library>().clone();
        let id = id.to_owned();
        async move { lib.upload(&id).is_some_and(|u| u.phase == expected) }
    })
    .await;
}

pub fn normalized_upload_dialog(value: &Value) -> Value {
    json!({
        "open": value["open"],
        "hasActive": value["active_id"].is_string(),
        "signedInAfterFailure": value["signed_in_after_failure"],
    })
}

pub fn toast_count(fixture: &Fixture, key: &str) -> usize {
    fixture
        .host
        .app()
        .store()
        .get(UI_TOASTS_KEY)
        .and_then(|s| s.value.as_array().cloned())
        .map_or(0, |items| {
            items.iter().filter(|item| item["key"] == key).count()
        })
}

pub fn latest_toast_id(fixture: &Fixture, key: &str) -> Option<u64> {
    fixture
        .host
        .app()
        .store()
        .get(UI_TOASTS_KEY)
        .and_then(|s| s.value.as_array().cloned())
        .and_then(|items| {
            items
                .iter()
                .filter(|item| item["key"] == key)
                .filter_map(|item| item["id"].as_u64())
                .max()
        })
}
