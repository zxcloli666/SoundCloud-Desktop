use crate::common;

use std::fs;
use std::path::Path;

use common::{FAKE_TOKEN, Fixture, eventually, slice, subscribe};
use sc_api::testing::{Hit, Reply, Server};
use sc_pay::testing::FakePayWindow;
use scd_host::PaySetup;
use serde_json::{Value, json};

const TEST_KEYS: &str = "test:WGZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmY=";
const RUNNER_CAPS: &str = "runner=3; flows=open,qr,card_form,confirm,script";
const PLAIN_CAPS: &str = "runner=3; flows=open,qr,script";
const OLD_DEVICE: &str = "old-device-1";

const SLICES: [&str; 17] = [
    sc_pay::PLANS_KEY,
    sc_pay::CHOOSER_KEY,
    sc_pay::ORDER_KEY,
    sc_pay::SUBSCRIPTION_KEY,
    sc_pay::BINDS_KEY,
    sc_pay::CARD_LINK_KEY,
    sc_pay::SBP_LINK_KEY,
    sc_pay::SHARED_KEY,
    sc_pay::REDEEM_KEY,
    sc_pay::GROWTH_KEY,
    sc_pay::PARTNER_KEY,
    sc_pay::OFFER_KEY,
    sc_pay::MOMENT_KEY,
    sc_pay::WINBACK_KEY,
    sc_pay::DISCORD_KEY,
    sc_pay::VIEWER_AURA_KEY,
    sc_pay::AURA_PRESETS_KEY,
];

fn answer(hit: &Hit) -> Reply {
    match (hit.method.as_str(), hit.path.split('?').next()) {
        ("GET", Some("/api/plans")) => Reply::json(200, &plans().to_string()),
        ("POST", Some("/api/partners/attach")) => Reply::json(
            200,
            &json!({
                "status": "attached",
                "ineligible_reason": null,
                "attribution": {
                    "id": "attr-1",
                    "partner_id": "part-1",
                    "partner_name": "Vanya",
                    "slug": "vanya",
                    "choice": "discount",
                    "allowed_choices": ["days", "discount"],
                    "bonus_days": 14,
                    "discount_pct": 30,
                    "expires_at": 2_000_000_000,
                    "attached_at": 1_900_000_000,
                    "is_returning": false
                }
            })
            .to_string(),
        ),
        _ => Reply::json(404, r#"{"message":"not_found"}"#),
    }
}

fn plans() -> Value {
    json!({
        "api": 2,
        "plans": [
            { "id": "m1", "months": 1, "period_days": 30, "savings_pct": 0, "price": { "RUB": 299, "USD": 399, "XTR": 199 } }
        ],
        "shared": [],
        "methods": []
    })
}

fn old_profile(dir: &Path) {
    common::legacy_files(dir);
    let device = json!({ "device_id": OLD_DEVICE });
    fs::write(dir.join("call_device.json"), device.to_string()).unwrap();
}

async fn plans_after_refresh(fixture: &Fixture) -> Value {
    let cookie = fixture.login().await;
    fixture.rpc(&cookie, "pay.refresh_plans", json!(null)).await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &SLICES).await;
    for key in SLICES {
        slice(&snapshot, key);
    }
    slice(&snapshot, sc_pay::PLANS_KEY).clone()
}

#[tokio::test]
async fn pay_runs_on_the_shell_window_with_the_old_device_id() {
    let pay = Server::start(answer).await;
    let setup = PaySetup {
        base: pay.base.clone(),
        keys: TEST_KEYS.to_owned(),
        window: Some(FakePayWindow::new(Vec::new())),
    };
    let fixture = common::start_custom(old_profile, move |s| s.pay = setup).await;
    let plans = plans_after_refresh(&fixture).await;
    assert_eq!(plans["loaded"], true);
    assert_eq!(plans["runner_supported"], true);
    assert_eq!(plans["plans"][0]["id"], "m1");
    let hits = pay.hits();
    let asked = hits.iter().find(|hit| hit.path == "/api/plans").unwrap();
    assert_eq!(asked.header("x-pay-caps"), Some(RUNNER_CAPS));
    assert_eq!(asked.header("x-pay-source"), Some("desktop"));
    assert_eq!(asked.header("x-session-id"), Some(FAKE_TOKEN));
    eventually(
        "the subscription is asked with the old device id",
        async || {
            pay.hits()
                .iter()
                .any(|hit| hit.path == format!("/api/me/subscription?device_id={OLD_DEVICE}"))
        },
    )
    .await;
}

#[tokio::test]
async fn without_a_shell_window_card_flows_are_off_and_a_device_id_is_kept() {
    let pay = Server::start(answer).await;
    let setup = PaySetup {
        base: pay.base.clone(),
        keys: TEST_KEYS.to_owned(),
        window: None,
    };
    let fixture = common::start_custom(|_| {}, move |s| s.pay = setup).await;
    let plans = plans_after_refresh(&fixture).await;
    assert_eq!(plans["loaded"], true);
    assert_eq!(plans["runner_supported"], false);
    let hits = pay.hits();
    let asked = hits.iter().find(|hit| hit.path == "/api/plans").unwrap();
    assert_eq!(asked.header("x-pay-caps"), Some(PLAIN_CAPS));
    let stored = fs::read(fixture.dir.path().join("call_device.json")).unwrap();
    let stored: Value = serde_json::from_slice(&stored).unwrap();
    let id = stored["device_id"].as_str().unwrap();
    assert_eq!(id.len(), 36, "{id}");
    assert_eq!(
        fixture
            .host
            .app()
            .state::<sc_pay::Pay>()
            .client()
            .device_id(),
        Some(id)
    );
}

#[tokio::test]
async fn ref_deep_link_attaches_partner_and_navigates_to_star() {
    let pay = Server::start(answer).await;
    let setup = PaySetup {
        base: pay.base.clone(),
        keys: TEST_KEYS.to_owned(),
        window: None,
    };
    let fixture = common::start_custom(old_profile, move |s| s.pay = setup).await;
    let cookie = fixture.login().await;

    eventually("auth logged in", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(sc_auth::SLICE_KEY)
                .is_some_and(|v| v.value["logged_in"] == true)
        }
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "link.incoming",
            json!({ "text": "sc://ref/Vanya?bonus=discount" }),
        )
        .await;

    eventually("partner slice attached", || {
        let store = fixture.host.app().store().clone();
        async move {
            store.get(sc_pay::PARTNER_KEY).is_some_and(|v| {
                v.value["status"] == "attached"
                    && v.value["attribution"]["slug"] == "vanya"
                    && v.value["attribution"]["choice"] == "discount"
            })
        }
    })
    .await;

    eventually("route navigated to star", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(scd_host::UI_ROUTE_KEY)
                .is_some_and(|v| v.value["pathname"] == "/star")
        }
    })
    .await;

    let attach_hit = pay
        .hits()
        .into_iter()
        .find(|hit| hit.path == "/api/partners/attach")
        .unwrap();
    assert_eq!(attach_hit.header("x-pay-source"), Some("desktop"));
}
