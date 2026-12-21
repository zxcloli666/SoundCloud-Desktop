use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::Change;
use sc_library::{Library, ListKey};
use scd_host::UI_MOMENTS_KEY;
use serde_json::{Value, json};

fn moment_track(id: u64, suffix: &str) -> Value {
    let urn = format!("soundcloud:tracks:{id}");
    json!({
        "id": id,
        "urn": urn,
        "track": {
            "id": id,
            "urn": urn,
            "title": format!("Moment Track {id}{suffix}"),
            "duration": 200_000,
            "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
            "highlight": { "startMs": 1_000, "lengthMs": 8_000 },
            "user": {
                "id": 11,
                "urn": "soundcloud:users:11",
                "username": "Kavinsky"
            }
        }
    })
}

fn moments_answer(hit: &Hit) -> Reply {
    moments_answer_rev(hit, 0)
}

fn moments_answer_rev(hit: &Hit, rev: usize) -> Reply {
    let suffix = if rev == 0 {
        String::new()
    } else {
        format!(" v{rev}")
    };
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    let body = match (hit.method.as_str(), path) {
        ("GET", "/me") => return Reply::json(200, common::USER),
        ("GET", "/me/subscription") => json!({ "premium": true }),
        ("GET", "/recommendations/wave") => json!({
            "tracks": [
                moment_track(501, &suffix),
                moment_track(502, &suffix),
                moment_track(503, &suffix),
                moment_track(504, &suffix)
            ],
            "cursor": ""
        }),
        ("GET", p) if p.starts_with("/tracks/") && p.ends_with("/stream") => {
            return common::answer(hit);
        }
        ("GET", "/audio/1") => return common::answer(hit),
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
        async move { store.get(UI_MOMENTS_KEY).is_some_and(|v| pred(&v.value)) }
    })
    .await;
    (*fixture
        .host
        .app()
        .store()
        .get(UI_MOMENTS_KEY)
        .unwrap()
        .value)
        .clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn moments_steps_forward_backward_and_hands_off_to_full_player() {
    let api = Server::start(moments_answer).await;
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
        .rpc(&cookie, "ui.moments_mount", json!({ "mounted": true }))
        .await;

    let first = wait_slice(&fixture, "moments ready", |v| v["status"] == "ready").await;
    assert_eq!(first["current"]["urn"], "soundcloud:tracks:501");
    assert_eq!(first["next"]["urn"], "soundcloud:tracks:502");
    assert_eq!(first["can_prev"], false);
    assert_eq!(first["can_next"], true);
    let settled = wait_slice(&fixture, "moment preview settled", |v| {
        v["current"]["urn"] == "soundcloud:tracks:501" && v["current"]["loading"] == false
    })
    .await;
    assert_eq!(settled["current"]["loading"], false);

    assert_eq!(
        fixture
            .rpc(&cookie, "ui.moments_step", json!({ "delta": 1 }))
            .await,
        true
    );
    let second = wait_slice(&fixture, "step next", |v| v["index"] == 1).await;
    assert_eq!(second["current"]["urn"], "soundcloud:tracks:502");
    assert_eq!(second["direction"], 1);
    assert_eq!(second["can_prev"], true);

    assert_eq!(
        fixture
            .rpc(&cookie, "ui.moments_step", json!({ "delta": -1 }))
            .await,
        true
    );
    let back = wait_slice(&fixture, "step prev", |v| v["index"] == 0).await;
    assert_eq!(back["current"]["urn"], "soundcloud:tracks:501");
    assert_eq!(back["direction"], -1);

    assert_eq!(
        fixture
            .rpc(
                &cookie,
                "ui.moments_listen_full",
                json!({ "urn": "soundcloud:tracks:501" })
            )
            .await,
        true
    );
    let handed = wait_slice(&fixture, "handed", |v| v["current"]["handed"] == true).await;
    assert_eq!(handed["current"]["urn"], "soundcloud:tracks:501");
    let now = (*fixture.host.app().store().get("player.now").unwrap().value).clone();
    assert_eq!(now["track"], "soundcloud:tracks:501");

    fixture
        .rpc(&cookie, "ui.moments_mount", json!({ "mounted": false }))
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn moments_hidden_skips_slices_and_rebuilds_once_on_show() {
    let rev = Arc::new(AtomicUsize::new(0));
    let r_srv = rev.clone();
    let api = Server::start(move |hit| moments_answer_rev(hit, r_srv.load(Ordering::SeqCst))).await;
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
        .rpc(&cookie, "ui.moments_mount", json!({ "mounted": true }))
        .await;
    wait_slice(&fixture, "moments ready", |v| v["status"] == "ready").await;

    fixture.host.set_surface("main", false);
    eventually("hidden", || {
        let a = app.clone();
        async move { !a.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(40)).await;
    let mut rx = store.bus().subscribe();
    let published = |rx: &mut tokio::sync::broadcast::Receiver<Change>| -> Vec<Value> {
        let mut values = Vec::new();
        while let Ok(msg) = rx.try_recv() {
            if let Change::Slice(s) = msg
                && s.key.as_ref() == UI_MOMENTS_KEY
            {
                values.push((*s.value).clone());
            }
        }
        values
    };

    rev.store(2, Ordering::SeqCst);
    app.state::<Library>()
        .refresh(&ListKey::Moments { start: None });
    eventually("track updated while hidden", || {
        let s = store.clone();
        async move {
            s.get("track:soundcloud:tracks:501")
                .is_some_and(|v| v.value["title"] == "Moment Track 501 v2")
        }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    assert!(published(&mut rx).is_empty());

    fixture.host.set_surface("main", true);
    wait_slice(&fixture, "moments caught up", |v| {
        v["current"]["title"]
            .as_str()
            .is_some_and(|t| t.ends_with(" v2"))
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    let shown = published(&mut rx);
    assert!(!shown.is_empty());
    assert!(shown.windows(2).all(|pair| pair[0] != pair[1]));
}
