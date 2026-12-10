use crate::common;

use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use common::eventually;
use sc_api::testing::{Reply, Server, endpoints};
use sc_app::Change;
use scd_host::{UI_LIBRARY_BADGE_KEY, UI_SUPERLIKE_LIMIT_KEY};
use serde_json::{Value, json};

fn recent_iso() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(1_796_000_000)
        .saturating_sub(3600);
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!(
        "{:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        y + i64::from(m <= 2),
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

async fn wait_slice(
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

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn hidden_window_gates_library_badge_until_show() {
    let now = recent_iso();
    let releases = Arc::new(Mutex::new(vec![json!({
        "id": 401,
        "urn": "soundcloud:tracks:401",
        "title": "Initial Release",
        "duration": 180_000,
        "created_at": now,
        "user": { "id": 11, "urn": "soundcloud:users:11", "username": "Kavinsky" }
    })]));
    let api_rel = Arc::clone(&releases);
    let api = Server::start(move |hit| {
        let path = hit.path.split('?').next().unwrap_or(&hit.path);
        let body = match (hit.method.as_str(), path) {
            ("GET", "/me") => return Reply::json(200, common::USER),
            ("GET", "/me/subscription") => json!({ "premium": true }),
            ("GET", "/me/followings/tracks") => {
                json!({ "collection": api_rel.lock().unwrap().clone(), "has_more": false })
            }
            ("GET", "/history") => json!({ "collection": [] }),
            _ => json!({}),
        };
        Reply::json(200, &body.to_string())
    })
    .await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(
        |dir| {
            common::legacy_files(dir);
            let seen = json!({
                "state": {
                    "owner": "soundcloud:users:7",
                    "urns": ["soundcloud:tracks:401"],
                },
                "version": 0,
            });
            fs::write(dir.join("sc-releases-seen.json"), seen.to_string()).unwrap();
        },
        move |setup| {
            setup.api = endpoints(&api_base, &api_base, &closed);
            setup.bases = common::bases(&api_base);
            setup.library_timing.release_first = Duration::from_millis(60);
            setup.library_timing.release_every = Duration::from_millis(80);
        },
    )
    .await;
    let _cookie = fixture.login().await;
    wait_slice(&fixture, "badge initial 1", UI_LIBRARY_BADGE_KEY, |v| {
        v["count"] == 1
    })
    .await;

    fixture.host.set_surface("main", false);
    let app = fixture.host.app().clone();
    eventually("drawing off", || {
        let app = app.clone();
        async move { !app.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;

    let badge_pub = Arc::new(AtomicUsize::new(0));
    let bc = Arc::clone(&badge_pub);
    let mut rx = app.store().bus().subscribe();
    let watch = tokio::spawn(async move {
        while let Ok(change) = rx.recv().await {
            if let Change::Slice(slice) = change
                && slice.key.as_ref() == UI_LIBRARY_BADGE_KEY
            {
                bc.fetch_add(1, Ordering::SeqCst);
            }
        }
    });

    releases.lock().unwrap().insert(
        0,
        json!({
            "id": 402,
            "urn": "soundcloud:tracks:402",
            "title": "Hidden Release",
            "duration": 180_000,
            "created_at": recent_iso(),
            "user": { "id": 12, "urn": "soundcloud:users:12", "username": "Lorn" }
        }),
    );
    tokio::time::sleep(Duration::from_millis(240)).await;
    assert_eq!(badge_pub.load(Ordering::SeqCst), 0);

    fixture.host.set_surface("main", true);
    wait_slice(
        &fixture,
        "badge catches up on show",
        UI_LIBRARY_BADGE_KEY,
        |v| v["count"] == 2 && v["label"] == "2",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(120)).await;
    assert_eq!(badge_pub.load(Ordering::SeqCst), 1);
    watch.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn hidden_window_gates_superlike_limit_until_show() {
    let api = Server::start(move |hit| {
        let path = hit.path.split('?').next().unwrap_or(&hit.path);
        if hit.method == "POST" && path.starts_with("/superlikes/") {
            return Reply::json(402, r#"{"code":"superlike_limit_reached"}"#);
        }
        let body = match (hit.method.as_str(), path) {
            ("GET", "/me") => return Reply::json(200, common::USER),
            ("GET", "/me/subscription") => json!({ "premium": false }),
            ("GET", "/superlikes/quota") => json!({ "used": 10, "limit": 10 }),
            ("GET", "/superlikes") => json!({ "collection": [], "next_href": Value::Null }),
            _ => json!({}),
        };
        Reply::json(200, &body.to_string())
    })
    .await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;
    wait_slice(&fixture, "auth ready", sc_auth::SLICE_KEY, |v| {
        v["validated"] == true
    })
    .await;
    fixture.rpc(&cookie, "library.quota", json!(null)).await;

    fixture.host.set_surface("main", false);
    let app = fixture.host.app().clone();
    eventually("drawing off", || {
        let app = app.clone();
        async move { !app.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;

    let limit_pub = Arc::new(AtomicUsize::new(0));
    let lc = Arc::clone(&limit_pub);
    let mut rx = app.store().bus().subscribe();
    let watch = tokio::spawn(async move {
        while let Ok(change) = rx.recv().await {
            if let Change::Slice(slice) = change
                && slice.key.as_ref() == UI_SUPERLIKE_LIMIT_KEY
            {
                lc.fetch_add(1, Ordering::SeqCst);
            }
        }
    });

    fixture
        .rpc(
            &cookie,
            "library.superlike",
            json!({ "urn": "soundcloud:tracks:409", "on": true }),
        )
        .await;
    tokio::time::sleep(Duration::from_millis(160)).await;
    assert_eq!(limit_pub.load(Ordering::SeqCst), 0);

    fixture.host.set_surface("main", true);
    wait_slice(
        &fixture,
        "limit catches up on show",
        UI_SUPERLIKE_LIMIT_KEY,
        |v| v["open"] == true && v["wantedUrn"] == "soundcloud:tracks:409",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(120)).await;
    assert_eq!(limit_pub.load(Ordering::SeqCst), 1);
    watch.abort();
}
