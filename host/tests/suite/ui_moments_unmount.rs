use crate::common;

use std::time::Duration;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::Change;
use serde_json::{Value, json};
use tokio::sync::broadcast::error::RecvError;

fn moment_track(id: u64) -> Value {
    let urn = format!("soundcloud:tracks:{id}");
    json!({
        "id": id,
        "urn": urn,
        "track": {
            "id": id,
            "urn": urn,
            "title": format!("Moment Track {id}"),
            "duration": 200_000,
            "highlight": { "startMs": 1_000, "lengthMs": 8_000 },
            "user": { "id": 11, "urn": "soundcloud:users:11", "username": "Kavinsky" }
        }
    })
}

fn moments_answer(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    let body = match (hit.method.as_str(), path) {
        ("GET", "/me") => return Reply::json(200, common::USER),
        ("GET", "/me/subscription") => json!({ "premium": true }),
        ("GET", "/recommendations/wave") => json!({
            "tracks": [moment_track(501), moment_track(502), moment_track(503)],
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

const ROUNDS: usize = 150;

async fn mount(app: sc_app::App, mounted: bool) {
    let _ = app
        .dispatch_args("ui.moments_mount", json!({ "mounted": mounted }))
        .await;
}

fn spin(span: Duration) {
    let start = std::time::Instant::now();
    while start.elapsed() < span {
        std::hint::spin_loop();
    }
}

fn preview_phase(store: &sc_app::Store) -> String {
    store
        .get(sc_player::PREVIEW_KEY)
        .and_then(|s| s.value["phase"].as_str().map(str::to_owned))
        .unwrap_or_default()
}

async fn stays_idle(store: &sc_app::Store) -> bool {
    let mut bus = store.bus().subscribe();
    let became_idle = tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if preview_phase(store) == "idle" {
                return true;
            }
            match bus.recv().await {
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return preview_phase(store) == "idle",
            }
        }
    })
    .await
    .unwrap_or(false);
    if !became_idle {
        return false;
    }
    let stayed = tokio::time::timeout(Duration::from_millis(30), async {
        loop {
            match bus.recv().await {
                Ok(Change::Slice(slice)) if slice.key.as_ref() == sc_player::PREVIEW_KEY => {
                    if slice.value["phase"].as_str().unwrap_or_default() != "idle" {
                        return false;
                    }
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {
                    if preview_phase(store) != "idle" {
                        return false;
                    }
                }
                Err(RecvError::Closed) => return preview_phase(store) == "idle",
            }
        }
    })
    .await;
    match stayed {
        Ok(ok) => ok,
        Err(_) => preview_phase(store) == "idle",
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn moment_never_plays_after_the_page_was_left() {
    let api = Server::start(moments_answer).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let _cookie = fixture.login().await;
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
    mount(app.clone(), true).await;
    eventually("moments ready", || {
        let s = store.clone();
        async move {
            s.get(
                sc_library::ListKey::Moments { start: None }
                    .family_key()
                    .as_str(),
            )
            .is_some()
        }
    })
    .await;
    mount(app.clone(), false).await;

    let rounds = std::env::var("SCD_MOMENTS_UNMOUNT_ROUNDS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(ROUNDS);
    let mut leaked = 0;
    for round in 0..rounds {
        let up = tokio::spawn(mount(app.clone(), true));
        spin(Duration::from_micros(3 * (round as u64 % 40)));
        let down = tokio::spawn(mount(app.clone(), false));
        let _ = tokio::join!(up, down);
        mount(app.clone(), false).await;
        if !stays_idle(&store).await {
            leaked += 1;
            mount(app.clone(), true).await;
            mount(app.clone(), false).await;
            tokio::time::sleep(Duration::from_millis(40)).await;
        }
    }
    assert_eq!(
        leaked, 0,
        "moment kept playing after unmount in {leaked} of {rounds} rounds"
    );
}
