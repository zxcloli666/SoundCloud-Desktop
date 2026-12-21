use crate::common;

use std::sync::{Arc, Mutex};

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use scd_host::{UI_SUPERLIKE_LIMIT_KEY, UI_TOASTS_KEY};
use serde_json::{Value, json};

fn track(id: u64, title: &str, artist: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "genre": "Synthwave",
        "duration": 200_000,
        "playback_count": 1000 + id,
        "likes_count": 50 + id,
        "created_at": "2026-12-06T12:00:00Z",
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": {
            "id": id + 100,
            "urn": format!("soundcloud:users:{}", id + 100),
            "username": artist,
        }
    })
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

struct SuperState {
    urns: Vec<String>,
    limit: u32,
    quota_ready: bool,
}

fn super_answer(st: &Arc<Mutex<SuperState>>, hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    let catalog = |urn: &str| {
        let id = urn
            .rsplit(':')
            .next()
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);
        track(id, &format!("Track {id}"), "Artist")
    };
    if let Some(raw) = path.strip_prefix("/superlikes/")
        && raw != "quota"
        && raw != "order"
    {
        let urn = raw.replace("%3A", ":").replace("%3a", ":");
        let mut guard = st.lock().unwrap();
        if hit.method == "DELETE" {
            guard.urns.retain(|u| u != &urn);
            return Reply::json(
                200,
                &json!({ "used": guard.urns.len(), "limit": guard.limit }).to_string(),
            );
        }
        if hit.method == "POST" {
            if guard.urns.len() as u32 >= guard.limit && !guard.urns.contains(&urn) {
                return Reply::json(402, r#"{"code":"superlike_limit_reached"}"#);
            }
            if !guard.urns.contains(&urn) {
                guard.urns.push(urn);
            }
            return Reply::json(
                200,
                &json!({ "used": guard.urns.len(), "limit": guard.limit }).to_string(),
            );
        }
    }
    let body = match (hit.method.as_str(), path) {
        ("GET", "/me") => return Reply::json(200, common::USER),
        ("GET", "/me/subscription") => json!({ "premium": false }),
        ("GET", "/superlikes/quota") => {
            let guard = st.lock().unwrap();
            if !guard.quota_ready {
                return Reply::json(503, r#"{"error":"unavailable"}"#);
            }
            json!({ "used": guard.urns.len(), "limit": guard.limit })
        }
        ("GET", "/superlikes") => {
            let guard = st.lock().unwrap();
            let items: Vec<Value> = guard.urns.iter().map(|u| catalog(u)).collect();
            json!({ "collection": items, "next_href": Value::Null })
        }
        _ => json!({}),
    };
    Reply::json(200, &body.to_string())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn superlike_limit_modal_frees_extra_slot_then_moves_with_toast() {
    let state = Arc::new(Mutex::new(SuperState {
        urns: vec![
            "soundcloud:tracks:101".into(),
            "soundcloud:tracks:102".into(),
            "soundcloud:tracks:103".into(),
        ],
        limit: 2,
        quota_ready: true,
    }));
    let api_state = Arc::clone(&state);
    let api = Server::start(move |hit| super_answer(&api_state, hit)).await;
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
    let ok = fixture
        .rpc(
            &cookie,
            "library.superlike",
            json!({ "urn": "soundcloud:tracks:105", "on": true }),
        )
        .await;
    assert_eq!(ok, json!(false));

    let view = wait_slice(&fixture, "limit modal open", UI_SUPERLIKE_LIMIT_KEY, |v| {
        v["open"] == true && v["slots"].as_array().is_some_and(|a| a.len() == 3)
    })
    .await;
    assert_eq!(view["wanted_urn"], json!("soundcloud:tracks:105"));
    assert_eq!(view["to_free"], json!(2));
    assert_eq!(view["limit"], json!(2));
    assert!(
        fixture
            .host
            .app()
            .store()
            .get(UI_TOASTS_KEY)
            .unwrap()
            .value
            .as_array()
            .unwrap()
            .is_empty()
    );

    let removed = fixture
        .rpc(
            &cookie,
            "ui.superlike_limit_pick",
            json!({ "from_urn": "soundcloud:tracks:101" }),
        )
        .await;
    assert_eq!(removed, json!(true));
    let after = wait_slice(&fixture, "toFree 1", UI_SUPERLIKE_LIMIT_KEY, |v| {
        v["open"] == true && v["to_free"] == 1 && v["busy_urn"].is_null()
    })
    .await;
    assert_eq!(after["used"], json!(2));

    let moved = fixture
        .rpc(
            &cookie,
            "ui.superlike_limit_pick",
            json!({ "from_urn": "soundcloud:tracks:102" }),
        )
        .await;
    assert_eq!(moved, json!(true));
    wait_slice(&fixture, "modal closed", UI_SUPERLIKE_LIMIT_KEY, |v| {
        v["open"] == false
    })
    .await;
    wait_slice(&fixture, "moved toast", UI_TOASTS_KEY, |v| {
        v.as_array().is_some_and(|a| {
            a.iter()
                .any(|t| t["key"] == "superlike.moved" && t["tone"] == "ok")
        })
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "library.superlike",
            json!({ "urn": "soundcloud:tracks:106", "on": true }),
        )
        .await;
    wait_slice(&fixture, "reopened", UI_SUPERLIKE_LIMIT_KEY, |v| {
        v["open"] == true
    })
    .await;
    fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    wait_slice(&fixture, "closed via escape", UI_SUPERLIKE_LIMIT_KEY, |v| {
        v["open"] == false
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn superlike_limit_unknown_quota_stays_loading_until_counts_arrive() {
    let state = Arc::new(Mutex::new(SuperState {
        urns: vec![
            "soundcloud:tracks:101".into(),
            "soundcloud:tracks:102".into(),
            "soundcloud:tracks:103".into(),
        ],
        limit: 2,
        quota_ready: false,
    }));
    let api_state = Arc::clone(&state);
    let api = Server::start(move |hit| super_answer(&api_state, hit)).await;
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

    let ok = fixture
        .rpc(
            &cookie,
            "library.superlike",
            json!({ "urn": "soundcloud:tracks:105", "on": true }),
        )
        .await;
    assert_eq!(ok, json!(false));

    let view = wait_slice(
        &fixture,
        "modal open loading",
        UI_SUPERLIKE_LIMIT_KEY,
        |v| v["open"] == true && v["slots"].as_array().is_some_and(|a| a.len() == 3),
    )
    .await;
    assert_eq!(view["loading"], json!(true));
    assert_eq!(view["limit"], json!(0));
    assert_eq!(view["used"], json!(0));
    assert_eq!(view["to_free"], json!(0));
    let refused = fixture
        .rpc(
            &cookie,
            "ui.superlike_limit_pick",
            json!({ "from_urn": "soundcloud:tracks:101" }),
        )
        .await;
    assert_eq!(refused, json!(false));

    state.lock().unwrap().quota_ready = true;
    fixture.rpc(&cookie, "library.quota", json!(null)).await;
    let loaded = wait_slice(&fixture, "quota arrived", UI_SUPERLIKE_LIMIT_KEY, |v| {
        v["open"] == true && v["loading"] == false
    })
    .await;
    assert_eq!(loaded["limit"], json!(2));
    assert_eq!(loaded["used"], json!(3));
    assert_eq!(loaded["to_free"], json!(2));
}
