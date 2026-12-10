use crate::common;

use std::time::Duration;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use scd_host::UI_USER_HERO_KEY;
use serde_json::{Value, json};

const ROUNDS: usize = 200;
const URN: &str = "soundcloud:users:7";

fn answer(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    let body = match (hit.method.as_str(), path) {
        ("GET", "/me") | ("GET", "/users/soundcloud%3Ausers%3A7") => json!({
            "id": 7, "urn": URN, "username": "fixture", "full_name": "Fixture Owner",
            "followers_count": 40, "followings_count": 2, "track_count": 2,
            "playlist_count": 2, "public_favorites_count": 2
        }),
        ("GET", "/me/subscription") => json!({ "premium": true }),
        _ => json!({ "collection": [], "has_more": false }),
    };
    Reply::json(200, &body.to_string())
}

async fn mount(app: sc_app::App, urn: Option<&'static str>) {
    let _ = app
        .dispatch_args("ui.user_mount", json!({ "urn": urn }))
        .await;
}

fn spin(span: Duration) {
    let start = std::time::Instant::now();
    while start.elapsed() < span {
        std::hint::spin_loop();
    }
}

fn hero_urn(store: &sc_app::Store) -> Value {
    store
        .get(UI_USER_HERO_KEY)
        .map(|s| s.value["urn"].clone())
        .unwrap_or(Value::Null)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn profile_is_cleared_when_the_page_is_left_even_while_a_sync_runs() {
    let api = Server::start(answer).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
        setup.pay.base = api_base.clone();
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
    mount(app.clone(), Some(URN)).await;
    eventually("hero loaded", || {
        let s = store.clone();
        async move { hero_urn(&s) == URN }
    })
    .await;

    let mut stale = 0;
    for round in 0..ROUNDS {
        let up = tokio::spawn(mount(app.clone(), Some(URN)));
        spin(Duration::from_micros(5 * (round as u64 % 40)));
        let down = tokio::spawn(mount(app.clone(), None));
        let _ = tokio::join!(up, down);
        mount(app.clone(), None).await;
        tokio::time::sleep(Duration::from_millis(5)).await;
        if hero_urn(&store) != "" {
            stale += 1;
        }
    }
    assert_eq!(
        stale, 0,
        "profile stayed after leaving in {stale} of {ROUNDS} rounds"
    );
}
