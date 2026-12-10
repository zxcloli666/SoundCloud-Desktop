use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::Change;
use sc_library::{Library, ListKey, StatsPeriod};
use scd_host::UI_RECAP_KEY;
use serde_json::{Value, json};

fn recap_answer(hit: &Hit) -> Reply {
    recap_answer_ms(hit, 240_000_000)
}

fn recap_answer_ms(hit: &Hit, listened_ms: u64) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    let body = match (hit.method.as_str(), path) {
        ("GET", "/me") => return Reply::json(200, common::USER),
        ("GET", "/me/subscription") => json!({ "premium": true }),
        ("GET", "/history/stats") => json!({
            "period": "year",
            "unit": "month",
            "from": "2026-01",
            "to": "2026-12",
            "totals": {
                "plays": 320,
                "listenedMs": listened_ms,
                "tracks": 88,
                "artists": 26
            },
            "topTracks": [
                { "trackUrn": "soundcloud:tracks:1", "title": "Nightcall", "artistName": "Kavinsky", "plays": 45, "listenedMs": 12_000_000 },
                { "trackUrn": "soundcloud:tracks:2", "title": "Acid Rain", "artistName": "Lorn", "plays": 32, "listenedMs": 9_000_000 },
                { "trackUrn": "soundcloud:tracks:3", "title": "Resonance", "artistName": "HOME", "plays": 28, "listenedMs": 7_000_000 }
            ],
            "topArtists": [
                { "artistName": "Kavinsky", "plays": 95, "tracks": 7, "listenedMs": 25_000_000 }
            ],
            "timeline": [{ "date": "2026-06", "plays": 45, "listenedMs": 12_000_000 }],
            "rhythm": [{ "weekday": 6, "hour": 22, "plays": 80 }]
        }),
        _ => json!({}),
    };
    Reply::json(200, &body.to_string())
}

async fn wait_slice(
    fixture: &common::Fixture,
    label: &str,
    pred: impl Fn(&Value) -> bool + Copy,
) -> Value {
    eventually(label, || {
        let store = fixture.host.app().store().clone();
        async move { store.get(UI_RECAP_KEY).is_some_and(|v| pred(&v.value)) }
    })
    .await;
    (*fixture.host.app().store().get(UI_RECAP_KEY).unwrap().value).clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn recap_builds_core_summary_and_steps_slides() {
    let api = Server::start(recap_answer).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;

    eventually("auth", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(sc_auth::SLICE_KEY)
                .is_some_and(|v| v.value["validated"] == true)
        }
    })
    .await;
    fixture
        .rpc(&cookie, "ui.recap_mount", json!({ "mounted": true }))
        .await;

    let ready = wait_slice(&fixture, "recap ready", |v| v["ready"] == true).await;
    assert_eq!(ready["summary"]["minutes"], 4000);
    assert_eq!(ready["slides"].as_array().unwrap().len(), 7);
    assert!(ready["shareText"].as_str().unwrap().contains("Kavinsky"));

    fixture
        .rpc(&cookie, "ui.recap_step", json!({ "delta": 1 }))
        .await;
    let slide1 = wait_slice(&fixture, "slide 1", |v| v["index"] == 1).await;
    assert_eq!(slide1["slides"][1], "time");

    fixture
        .rpc(&cookie, "ui.recap_goto", json!({ "index": 5 }))
        .await;
    let share = wait_slice(&fixture, "share slide", |v| v["index"] == 5).await;
    assert_eq!(share["slides"][5], "share");

    fixture
        .rpc(&cookie, "ui.recap_mark_shared", json!({ "copied": true }))
        .await;
    let copied = wait_slice(&fixture, "copied", |v| v["shareCopied"] == true).await;
    assert_eq!(copied["shareCopied"], true);

    fixture.rpc(&cookie, "ui.recap_restart", json!(null)).await;
    let reset = wait_slice(&fixture, "reset", |v| v["index"] == 0).await;
    assert_eq!(reset["shareCopied"], false);

    fixture
        .rpc(&cookie, "ui.recap_mount", json!({ "mounted": false }))
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn recap_hidden_skips_slices_and_rebuilds_once_on_show() {
    let ms = Arc::new(AtomicU64::new(240_000_000));
    let ms_srv = ms.clone();
    let api = Server::start(move |hit| recap_answer_ms(hit, ms_srv.load(Ordering::SeqCst))).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;
    let app = fixture.host.app().clone();
    let store = app.store().clone();
    eventually("auth", || {
        let s = store.clone();
        async move {
            s.get(sc_auth::SLICE_KEY)
                .is_some_and(|v| v.value["validated"] == true)
        }
    })
    .await;
    fixture
        .rpc(&cookie, "ui.recap_mount", json!({ "mounted": true }))
        .await;
    wait_slice(&fixture, "recap ready", |v| v["summary"]["minutes"] == 4000).await;

    fixture.host.set_surface("main", false);
    eventually("hidden", || {
        let a = app.clone();
        async move { !a.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(40)).await;
    let mut rx = store.bus().subscribe();
    let count_key = |rx: &mut tokio::sync::broadcast::Receiver<Change>| -> usize {
        let mut n = 0;
        while let Ok(msg) = rx.try_recv() {
            if let Change::Slice(s) = msg
                && s.key.as_ref() == UI_RECAP_KEY
            {
                n += 1;
            }
        }
        n
    };

    ms.store(300_000_000, Ordering::SeqCst);
    let key = ListKey::Stats {
        period: StatsPeriod::Year,
        offset: 0,
    };
    app.state::<Library>().refresh(&key);
    eventually("stats updated while hidden", || {
        let s = store.clone();
        let fk = key.family_key();
        async move {
            s.get(&fk)
                .is_some_and(|v| v.value["page"]["stats"]["totals"]["listenedMs"] == 300_000_000)
        }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    assert_eq!(count_key(&mut rx), 0);

    fixture.host.set_surface("main", true);
    wait_slice(&fixture, "recap caught up", |v| {
        v["summary"]["minutes"] == 5000
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    assert_eq!(count_key(&mut rx), 1);
}
