use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use scd_host::{UI_LYRICS_EDITOR_KEY, UI_LYRICS_PANEL_KEY, UI_PLAYER_TRACK_KEY, UI_TOASTS_KEY};
use serde_json::{Value, json};

const TRACK_1: &str = "soundcloud:tracks:401";

fn answer(hit: &Hit, fail_reset: &AtomicBool) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    match (hit.method.as_str(), path) {
        ("GET", "/me") => Reply::json(200, common::USER),
        ("GET", p) if p == format!("/lyrics/{TRACK_1}") => Reply::json(
            200,
            &json!({
                "status": "found",
                "source": "lrclib",
                "syncedLrc": "[00:02.00]Midnight glow",
                "plainText": Value::Null,
                "language": "en"
            })
            .to_string(),
        ),
        ("GET", "/lyrics/candidates") => Reply::json(
            200,
            &json!({
                "candidates": [{
                    "lrclibId": 9901,
                    "title": "Nightcall",
                    "artist": "Kavinsky",
                    "duration": 258.0,
                    "syncedLrc": "[00:01.00]Found candidate line",
                    "plainText": "Found candidate line"
                }]
            })
            .to_string(),
        ),
        ("PUT", p) if p.starts_with("/lyrics/") && p.ends_with("/own") => {
            Reply::json(200, r#"{"ok":true}"#)
        }
        ("DELETE", p) if p.starts_with("/lyrics/") && p.ends_with("/own") => {
            if fail_reset.load(Ordering::SeqCst) {
                Reply::json(500, r#"{"error":"boom"}"#)
            } else {
                Reply::json(200, r#"{"ok":true}"#)
            }
        }
        ("GET", p) if p.starts_with("/tracks/") && p.ends_with("/stream") => common::answer(hit),
        ("GET", "/audio/1") => common::answer(hit),
        _ => Reply::json(200, "{}"),
    }
}

fn seed_track(id: u64, title: &str, primary_artist: Option<&str>) -> Value {
    let mut obj = json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": 240_000,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "Kavinsky" }
    });
    if let Some(pid) = primary_artist {
        obj["enrichment"] = json!({
            "state": "enriched",
            "primary_artist": { "id": pid, "name": "Kavinsky" }
        });
    }
    obj
}

async fn wait_slice(
    fixture: &common::Fixture,
    key: &'static str,
    label: &str,
    pred: impl Fn(&Value) -> bool + Send + Sync + 'static,
) -> Value {
    let store = fixture.host.app().store().clone();
    eventually(label, move || {
        let store = store.clone();
        let ok = store.get(key).is_some_and(|v| pred(&v.value));
        async move { ok }
    })
    .await;
    (*fixture.host.app().store().get(key).unwrap().value).clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn editor_actions_and_track_column_rules_live_in_rust() {
    let fail_reset = Arc::new(AtomicBool::new(true));
    let fail_srv = fail_reset.clone();
    let api = Server::start(move |hit| answer(hit, &fail_srv)).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;
    wait_slice(&fixture, sc_auth::SLICE_KEY, "auth", |v| {
        v["validated"] == true
    })
    .await;

    let t1 = seed_track(401, "Nightcall", Some("art-42"));
    let t2 = seed_track(402, "Solo", None);
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": t1, "queue": [t1, t2] }),
        )
        .await;
    let pt1 = wait_slice(&fixture, UI_PLAYER_TRACK_KEY, "artist route primary", |v| {
        v["urn"] == TRACK_1 && v["artist_route"] == "/artist/art-42"
    })
    .await;
    assert_eq!(pt1["artist_route"], "/artist/art-42");

    fixture
        .rpc(
            &cookie,
            "ui.lyrics_open_panel",
            json!({ "tab": "lyrics", "right_panel_open": true }),
        )
        .await;
    let p0 = wait_slice(&fixture, UI_LYRICS_PANEL_KEY, "panel open", |v| {
        v["open"] == true && v["urn"] == TRACK_1
    })
    .await;
    assert_eq!(p0["cover_box_opacity"], 1.0);

    fixture
        .rpc(
            &cookie,
            "settings.patch",
            json!({ "video_place": "background", "video_cover_opacity": 0.4 }),
        )
        .await;
    let p1 = wait_slice(&fixture, UI_LYRICS_PANEL_KEY, "cover opacity", |v| {
        v["cover_box_opacity"]
            .as_f64()
            .is_some_and(|n| (n - 0.4).abs() < 0.01)
    })
    .await;
    assert!((p1["cover_box_opacity"].as_f64().unwrap() - 0.4).abs() < 0.01);

    let ed = fixture
        .rpc(
            &cookie,
            "ui.lyrics_editor_open",
            json!({ "urn": TRACK_1, "tab": null }),
        )
        .await;
    assert_eq!(ed["tab"], "find");
    assert_eq!(ed["busy"]["kind"], "idle");

    let bad_apply = fixture
        .rpc(
            &cookie,
            "ui.lyrics_editor_apply",
            json!({ "urn": TRACK_1, "lrclib_id": 123456 }),
        )
        .await;
    assert_eq!(bad_apply["tab"], "find");
    assert_eq!(bad_apply["failed"], "apply");

    fixture
        .rpc(&cookie, "lyrics.find_type", json!({ "query": "Nightcall" }))
        .await;
    wait_slice(&fixture, sc_lyrics::FIND_KEY, "candidates loaded", |v| {
        v["picks"].as_array().is_some_and(|a| !a.is_empty())
    })
    .await;

    let ok_apply = fixture
        .rpc(
            &cookie,
            "ui.lyrics_editor_apply",
            json!({ "urn": TRACK_1, "lrclib_id": 9901 }),
        )
        .await;
    assert_eq!(ok_apply["tab"], Value::Null);
    assert_eq!(ok_apply["failed"], Value::Null);
    assert_eq!(ok_apply["busy"]["kind"], "idle");

    let reset_fail = fixture
        .rpc(&cookie, "ui.lyrics_editor_reset", json!({ "urn": TRACK_1 }))
        .await;
    assert_eq!(reset_fail["busy"]["kind"], "idle");
    assert_eq!(reset_fail["failed"], "reset");
    wait_slice(&fixture, UI_TOASTS_KEY, "reset failed toast", |v| {
        v.as_array()
            .is_some_and(|arr| arr.iter().any(|t| t["key"] == "lyrics.reset_failed"))
    })
    .await;

    fail_reset.store(false, Ordering::SeqCst);
    let reset_ok = fixture
        .rpc(&cookie, "ui.lyrics_editor_reset", json!({ "urn": TRACK_1 }))
        .await;
    assert_eq!(reset_ok["failed"], Value::Null);

    fixture
        .rpc(
            &cookie,
            "ui.lyrics_editor_open",
            json!({ "urn": TRACK_1, "tab": "paste" }),
        )
        .await;
    let bad_paste = fixture
        .rpc(
            &cookie,
            "ui.lyrics_editor_paste",
            json!({ "urn": TRACK_1, "text": "   " }),
        )
        .await;
    assert_eq!(bad_paste["tab"], "paste");
    assert_eq!(bad_paste["failed"], "paste");

    fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    let closed_ed = wait_slice(
        &fixture,
        UI_LYRICS_EDITOR_KEY,
        "escape closes editor",
        |v| v["tab"].is_null(),
    )
    .await;
    assert_eq!(closed_ed["tab"], Value::Null);
    let still_open = fixture
        .host
        .app()
        .store()
        .get(UI_LYRICS_PANEL_KEY)
        .unwrap()
        .value["open"]
        .as_bool();
    assert_eq!(still_open, Some(true));

    fixture
        .rpc(
            &cookie,
            "ui.lyrics_editor_open",
            json!({ "urn": TRACK_1, "tab": "paste" }),
        )
        .await;
    let ok_paste = fixture
        .rpc(
            &cookie,
            "ui.lyrics_editor_paste",
            json!({ "urn": TRACK_1, "text": "[00:01.00]Pasted line\n[00:03.00]Second line" }),
        )
        .await;
    assert_eq!(ok_paste["tab"], Value::Null);
    assert_eq!(ok_paste["failed"], Value::Null);

    fixture.rpc(&cookie, "player.next", json!(null)).await;
    let pt2 = wait_slice(
        &fixture,
        UI_PLAYER_TRACK_KEY,
        "artist route fallback",
        |v| {
            v["urn"] == "soundcloud:tracks:402"
                && v["artist_route"] == "/user/soundcloud%3Ausers%3A7"
        },
    )
    .await;
    assert_eq!(pt2["artist_route"], "/user/soundcloud%3Ausers%3A7");

    fixture.host.set_surface("main", false);
    tokio::time::sleep(Duration::from_millis(30)).await;
    fixture.host.set_surface("main", true);
}
