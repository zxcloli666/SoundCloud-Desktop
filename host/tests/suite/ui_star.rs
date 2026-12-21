use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::Change;
use scd_host::{PaySetup, UI_STAR_USERS_KEY, UI_TOASTS_KEY};
use serde_json::{Value, json};

fn star_answer(hit: &Hit, second_member: bool) -> Reply {
    let raw_path = hit.path.split('?').next().unwrap_or(&hit.path);
    let path = raw_path.replace("%3A", ":").replace("%3a", ":");
    match (hit.method.as_str(), path.as_str()) {
        ("GET", "/me") => Reply::json(200, common::USER),
        ("GET", "/me/subscription") => Reply::json(200, r#"{"premium":true}"#),
        ("GET", "/api/plans") => Reply::json(
            200,
            &json!({ "api": 2, "plans": [], "shared": [], "methods": [] }).to_string(),
        ),
        ("GET", "/api/me/subscription") => Reply::json(
            200,
            &json!({
                "api": 2,
                "premium": true,
                "premium_until": 1_896_000_000,
                "star_since": 1_700_000_000,
                "last_ended_at": Value::Null,
                "sources": [],
                "renewal": Value::Null,
                "trial": { "available": false, "days": 3, "methods": [], "reason": Value::Null, "active": Value::Null },
                "discord": Value::Null
            })
            .to_string(),
        ),
        ("GET", "/api/binds") => Reply::json(200, &json!({ "api": 2, "methods": [] }).to_string()),
        ("GET", "/api/shared") => {
            let mut members = vec![json!({
                "sc_user_id": "42",
                "seat": 1,
                "joined_at": 1_790_000_000,
                "removable_at": 1_791_000_000
            })];
            if second_member {
                members.push(json!({
                    "sc_user_id": "43",
                    "seat": 2,
                    "joined_at": 1_792_000_000,
                    "removable_at": 1_793_000_000
                }));
            }
            Reply::json(
                200,
                &json!({
                    "api": 2,
                    "role": "owner",
                    "owner": {
                        "tier": "family",
                        "seats": 4,
                        "ends_at": 1_896_000_000,
                        "invite_code": "JOIN-ABCD-EFGH-JKLM",
                        "members": members
                    },
                    "member_of": Value::Null
                })
                .to_string(),
            )
        }
        ("POST", "/api/shared/invite") => Reply::json(
            200,
            &json!({ "api": 2, "invite_code": "JOIN-NEW1-NEW2-NEW3" }).to_string(),
        ),
        ("GET", "/users/soundcloud:users:42") => Reply::json(
            200,
            &json!({
                "id": 42,
                "urn": "soundcloud:users:42",
                "username": "Miku",
                "avatar_url": "https://i1.sndcdn.com/avatars-miku.png"
            })
            .to_string(),
        ),
        ("GET", "/users/soundcloud:users:43") => Reply::json(
            200,
            &json!({
                "id": 43,
                "urn": "soundcloud:users:43",
                "username": "Ren",
                "avatar_url": "https://i1.sndcdn.com/avatars-ren.png"
            })
            .to_string(),
        ),
        _ => Reply::json(200, "{}"),
    }
}

async fn wait_users(
    fixture: &common::Fixture,
    label: &str,
    pred: impl Fn(&Value) -> bool + Copy,
) -> Value {
    eventually(label, || {
        let store = fixture.host.app().store().clone();
        async move { store.get(UI_STAR_USERS_KEY).is_some_and(|v| pred(&v.value)) }
    })
    .await;
    (*fixture
        .host
        .app()
        .store()
        .get(UI_STAR_USERS_KEY)
        .unwrap()
        .value)
        .clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn star_resolves_shared_member_profiles_and_routes_pay_toasts() {
    let api = Server::start(|hit| star_answer(hit, false)).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
        setup.pay = PaySetup {
            base: api_base.clone(),
            ..PaySetup::default()
        };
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

    fixture.rpc(&cookie, "pay.open", json!({})).await;
    fixture
        .rpc(&cookie, "ui.star_mount", json!({ "mounted": true }))
        .await;

    let users = wait_users(&fixture, "member 42 resolved", |v| {
        v["users"]["42"]["username"] == "Miku"
    })
    .await;
    assert_eq!(
        users["users"]["42"]["avatar_url"],
        "https://i1.sndcdn.com/avatars-miku.png"
    );

    fixture
        .rpc(&cookie, "pay.shared_regenerate_invite", json!(null))
        .await;
    eventually("invite regenerated toast", || {
        let store = fixture.host.app().store().clone();
        async move {
            store.get(UI_TOASTS_KEY).is_some_and(|v| {
                v.value.as_array().is_some_and(|arr| {
                    arr.iter()
                        .any(|t| t["key"] == "pay.notice.invite_regenerated" && t["tone"] == "ok")
                })
            })
        }
    })
    .await;

    fixture
        .rpc(&cookie, "ui.star_mount", json!({ "mounted": false }))
        .await;
    let cleared = wait_users(&fixture, "cleared on unmount", |v| {
        v["users"].as_object().is_some_and(|m| m.is_empty())
    })
    .await;
    assert!(cleared["users"].as_object().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn star_hidden_skips_slices_and_rebuilds_once_on_show() {
    let second = Arc::new(AtomicBool::new(false));
    let second_srv = second.clone();
    let api = Server::start(move |hit| star_answer(hit, second_srv.load(Ordering::SeqCst))).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
        setup.pay = PaySetup {
            base: api_base.clone(),
            ..PaySetup::default()
        };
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

    fixture.rpc(&cookie, "pay.open", json!({})).await;
    fixture
        .rpc(&cookie, "ui.star_mount", json!({ "mounted": true }))
        .await;
    wait_users(&fixture, "initial member", |v| {
        v["users"]["42"]["username"] == "Miku"
    })
    .await;

    fixture.host.set_surface("main", false);
    eventually("hidden", || {
        let a = app.clone();
        async move { !a.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(40)).await;
    let mut rx = store.bus().subscribe();
    let collect_values = |rx: &mut tokio::sync::broadcast::Receiver<Change>| -> Vec<Value> {
        let mut out = Vec::new();
        while let Ok(msg) = rx.try_recv() {
            if let Change::Slice(s) = msg
                && s.key.as_ref() == UI_STAR_USERS_KEY
            {
                out.push((*s.value).clone());
            }
        }
        out
    };

    second.store(true, Ordering::SeqCst);
    fixture
        .rpc(&cookie, "pay.refresh_shared", json!(null))
        .await;
    tokio::time::sleep(Duration::from_millis(80)).await;
    assert!(collect_values(&mut rx).is_empty());

    fixture.host.set_surface("main", true);
    let shown = wait_users(&fixture, "second member on show", |v| {
        v["users"]["43"]["username"] == "Ren"
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    let published = collect_values(&mut rx);
    assert!(!published.is_empty());
    assert!(published.windows(2).all(|w| w[0] != w[1]));

    let expected = json!({
        "users": {
            "42": {
                "username": "Miku",
                "avatar_url": "https://i1.sndcdn.com/avatars-miku.png"
            },
            "43": {
                "username": "Ren",
                "avatar_url": "https://i1.sndcdn.com/avatars-ren.png"
            }
        }
    });
    assert_eq!(shown, expected);
}
