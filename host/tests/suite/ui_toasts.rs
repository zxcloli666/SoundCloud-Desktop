use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use scd_host::{PaySetup, UI_TOASTS_KEY};
use serde_json::{Value, json};

struct Flags {
    fail_remove: AtomicBool,
    fail_cancel: AtomicBool,
    trial_active: AtomicBool,
    renewal_on: AtomicBool,
}

fn server_reply(hit: &Hit, flags: &Flags) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    match (hit.method.as_str(), path) {
        ("GET", "/me") => Reply::json(200, common::USER),
        ("GET", "/me/subscription") => Reply::json(200, r#"{"premium":true}"#),
        ("GET", "/api/plans") => Reply::json(
            200,
            &json!({
                "api": 2,
                "plans": [{
                    "id": "m1",
                    "months": 1,
                    "period_days": 30,
                    "savings_pct": 0,
                    "price": { "RUB": 299, "USD": 399, "XTR": 199 }
                }],
                "shared": [],
                "methods": [{
                    "id": "sbp",
                    "tag": "ru",
                    "currency": "RUB",
                    "once": "qr",
                    "bind": "qr",
                    "renew_plans": ["m1"],
                    "period_days": null,
                    "gift": true,
                    "shared": true
                }]
            })
            .to_string(),
        ),
        ("GET", "/api/me/subscription") => {
            let active = if flags.trial_active.load(Ordering::SeqCst) {
                json!({
                    "method": "card_ru",
                    "ends_at": 1_896_000_000,
                    "charge_at": 1_896_000_000,
                    "amount_minor": 299,
                    "currency": "RUB"
                })
            } else {
                Value::Null
            };
            let renewal = if flags.renewal_on.load(Ordering::SeqCst) {
                json!({
                    "method": "card_ru",
                    "at": 1_896_000_000,
                    "amount_minor": 299,
                    "currency": "RUB",
                    "period_days": 30,
                    "relink": false,
                    "needs_confirm": true,
                    "trial": false
                })
            } else {
                Value::Null
            };
            Reply::json(
                200,
                &json!({
                    "api": 2,
                    "premium": true,
                    "premium_until": 1_896_000_000,
                    "star_since": 1_700_000_000,
                    "last_ended_at": Value::Null,
                    "sources": [],
                    "renewal": renewal,
                    "trial": {
                        "available": false,
                        "days": 3,
                        "methods": [],
                        "reason": Value::Null,
                        "active": active
                    },
                    "discord": Value::Null
                })
                .to_string(),
            )
        }
        ("GET", "/api/binds") => Reply::json(
            200,
            &json!({
                "api": 2,
                "methods": [
                    { "method": "card_ru", "state": "linked", "can_link": true, "flow": "card" },
                    { "method": "sbp", "state": "linked", "can_link": true, "flow": "qr" }
                ]
            })
            .to_string(),
        ),
        ("GET", "/api/shared") => Reply::json(
            200,
            &json!({ "api": 2, "role": "none", "owner": Value::Null, "member_of": Value::Null })
                .to_string(),
        ),
        ("POST", "/api/binds/remove") => {
            if flags.fail_remove.load(Ordering::SeqCst) {
                return Reply::json(500, r#"{"message":"fail"}"#);
            }
            Reply::json(
                200,
                &json!({
                    "api": 2,
                    "methods": [
                        { "method": "card_ru", "state": "none", "can_link": true, "flow": "card" },
                        { "method": "sbp", "state": "none", "can_link": true, "flow": "qr" }
                    ]
                })
                .to_string(),
            )
        }
        ("POST", "/api/subscription/cancel") => {
            if flags.fail_cancel.load(Ordering::SeqCst) {
                return Reply::json(500, r#"{"message":"fail"}"#);
            }
            Reply::json(200, r#"{"api":2,"ok":true,"premium_until":1896000000}"#)
        }
        ("POST", "/api/shared/remove") => Reply::json(200, r#"{"ok":true}"#),
        ("POST", "/api/shared/invite") => {
            Reply::json(200, r#"{"invite_code":"JOIN-NEW1-NEW2-NEW3"}"#)
        }
        ("POST", "/api/shared/leave") => Reply::json(200, r#"{"ok":true}"#),
        ("POST", "/api/shared/join") => Reply::json(409, r#"{"message":"plan_full"}"#),
        ("POST", "/api/checkout") => Reply::json(409, r#"{"message":"offer_used"}"#),
        _ => Reply::json(200, "{}"),
    }
}

async fn wait_toast(fixture: &common::Fixture, key: &'static str, tone: &'static str) {
    eventually(key, || {
        let store = fixture.host.app().store().clone();
        async move {
            store.get(UI_TOASTS_KEY).is_some_and(|v| {
                v.value
                    .as_array()
                    .is_some_and(|arr| arr.iter().any(|t| t["key"] == key && t["tone"] == tone))
            })
        }
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn pay_notice_events_flow_into_ui_toasts_slice() {
    let flags = Arc::new(Flags {
        fail_remove: AtomicBool::new(false),
        fail_cancel: AtomicBool::new(false),
        trial_active: AtomicBool::new(false),
        renewal_on: AtomicBool::new(false),
    });
    let flags_srv = flags.clone();
    let api = Server::start(move |hit| server_reply(hit, &flags_srv)).await;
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
        .rpc(
            &cookie,
            "pay.bind_remove",
            json!({ "method_id": "card_ru" }),
        )
        .await;
    wait_toast(&fixture, "pay.notice.bind_removed_card", "ok").await;

    fixture
        .rpc(&cookie, "pay.bind_remove", json!({ "method_id": "sbp" }))
        .await;
    wait_toast(&fixture, "pay.notice.bind_removed_sbp", "ok").await;

    flags.fail_remove.store(true, Ordering::SeqCst);
    fixture
        .rpc(
            &cookie,
            "pay.bind_remove",
            json!({ "method_id": "card_ru" }),
        )
        .await;
    wait_toast(&fixture, "pay.notice.bind_remove_failed", "bad").await;

    fixture
        .rpc(
            &cookie,
            "pay.cancel_subscription",
            json!({ "method_id": "card_ru" }),
        )
        .await;
    wait_toast(&fixture, "pay.notice.subscription_canceled", "ok").await;

    flags.fail_cancel.store(true, Ordering::SeqCst);
    fixture
        .rpc(
            &cookie,
            "pay.cancel_subscription",
            json!({ "method_id": "card_ru" }),
        )
        .await;
    wait_toast(&fixture, "pay.notice.subscription_cancel_failed", "bad").await;

    flags.trial_active.store(true, Ordering::SeqCst);
    flags.fail_cancel.store(false, Ordering::SeqCst);
    fixture
        .rpc(&cookie, "pay.refresh_subscription", json!(null))
        .await;
    fixture
        .rpc(
            &cookie,
            "pay.cancel_subscription",
            json!({ "method_id": "card_ru" }),
        )
        .await;
    wait_toast(&fixture, "pay.notice.trial_canceled", "ok").await;

    flags.fail_cancel.store(true, Ordering::SeqCst);
    fixture
        .rpc(
            &cookie,
            "pay.cancel_subscription",
            json!({ "method_id": "card_ru" }),
        )
        .await;
    wait_toast(&fixture, "pay.notice.trial_cancel_failed", "bad").await;

    fixture
        .rpc(&cookie, "pay.shared_remove", json!({ "member": "42" }))
        .await;
    wait_toast(&fixture, "pay.notice.seat_removed", "ok").await;

    fixture
        .rpc(&cookie, "pay.shared_regenerate_invite", json!(null))
        .await;
    wait_toast(&fixture, "pay.notice.invite_regenerated", "ok").await;

    fixture.rpc(&cookie, "pay.shared_leave", json!(null)).await;
    wait_toast(&fixture, "pay.notice.left_shared", "ok").await;

    fixture
        .rpc(
            &cookie,
            "pay.shared_join",
            json!({ "code": "JOIN-AAAA-BBBB-CCCC" }),
        )
        .await;
    wait_toast(&fixture, "pay.notice.shared_failed.plan_full", "bad").await;

    flags.renewal_on.store(true, Ordering::SeqCst);
    fixture
        .rpc(&cookie, "pay.refresh_subscription", json!(null))
        .await;
    fixture
        .rpc(&cookie, "pay.confirm_renewal", json!(null))
        .await;
    wait_toast(&fixture, "pay.notice.checkout_failed.offer_used", "bad").await;
}
