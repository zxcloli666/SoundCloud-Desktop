use std::future::Future;
use std::pin::Pin;

use sc_pay::{PayPageJudge, PayWindow, PayWindowEnd};
use serde_json::{Value, json};

pub struct PreviewPayWindow;

impl PayWindow for PreviewPayWindow {
    fn open<'a, 'b>(
        &'a self,
        _: String,
        _: PayPageJudge,
    ) -> Pin<Box<dyn Future<Output = PayWindowEnd> + Send + 'b>>
    where
        'a: 'b,
        Self: 'b,
    {
        Box::pin(async { PayWindowEnd::Closed })
    }

    fn close(&self) {}
}

pub fn plans_json() -> Value {
    json!({
        "api": 2,
        "plans": [
            { "id": "m1", "months": 1, "period_days": 30, "savings_pct": 0, "price": { "RUB": 299, "USD": 399, "XTR": 250 } },
            { "id": "m3", "months": 3, "period_days": 90, "savings_pct": 16, "price": { "RUB": 749, "USD": 999, "XTR": 620 } },
            { "id": "m12", "months": 12, "period_days": 365, "savings_pct": 33, "price": { "RUB": 2390, "USD": 3199, "XTR": 1990 } },
        ],
        "shared": [
            {
                "tier": "duo",
                "seats": 2,
                "plans": [
                    { "id": "m1", "months": 1, "period_days": 30, "savings_pct": 0, "price": { "RUB": 449, "USD": 599, "XTR": 370 } },
                    { "id": "m3", "months": 3, "period_days": 90, "savings_pct": 15, "price": { "RUB": 1149, "USD": 1499, "XTR": 950 } },
                    { "id": "m12", "months": 12, "period_days": 365, "savings_pct": 30, "price": { "RUB": 3790, "USD": 4999, "XTR": 3100 } },
                ]
            },
            {
                "tier": "family",
                "seats": 6,
                "plans": [
                    { "id": "m1", "months": 1, "period_days": 30, "savings_pct": 0, "price": { "RUB": 699, "USD": 899, "XTR": 580 } },
                    { "id": "m3", "months": 3, "period_days": 90, "savings_pct": 18, "price": { "RUB": 1749, "USD": 2299, "XTR": 1450 } },
                    { "id": "m12", "months": 12, "period_days": 365, "savings_pct": 34, "price": { "RUB": 5490, "USD": 7199, "XTR": 4550 } },
                ]
            }
        ],
        "methods": [
            { "id": "sbp", "tag": "ru", "currency": "RUB", "flow": "qr", "bind": { "flow": "qr", "currency": "RUB" }, "renew_plans": ["m1", "m3", "m12"], "period_days": null, "gift": true, "shared": true },
            { "id": "card_ru", "tag": "ru", "currency": "RUB", "flow": "open", "bind": { "flow": "card_form", "currency": "RUB" }, "renew_plans": ["m1", "m3", "m12"], "period_days": null, "gift": true, "shared": true },
            { "id": "card_intl", "tag": "world", "currency": "USD", "flow": "open", "bind": { "flow": "card_form", "currency": "USD" }, "renew_plans": ["m1", "m3", "m12"], "period_days": null, "gift": true, "shared": true },
            { "id": "crypto", "tag": "world", "currency": "USD", "flow": "open", "bind": null, "renew_plans": [], "period_days": null, "gift": true, "shared": true },
            { "id": "crypto_tg", "tag": "world", "currency": "USD", "flow": "open", "bind": null, "renew_plans": [], "period_days": null, "gift": true, "shared": false },
            { "id": "stars", "tag": "world", "currency": "XTR", "flow": "open", "bind": null, "renew_plans": [], "period_days": null, "gift": true, "shared": false },
        ]
    })
}

pub fn subscription_json(now: i64, mode: &str, renew_active: bool) -> Value {
    if mode == "free" {
        return json!({
            "api": 2,
            "premium": false,
            "premium_until": 0,
            "star_since": Value::Null,
            "last_ended_at": Value::Null,
            "sources": [],
            "renewal": Value::Null,
            "trial": {
                "available": true,
                "days": 3,
                "methods": ["sbp", "card_ru"],
                "reason": Value::Null,
                "active": Value::Null,
            },
            "discord": Value::Null,
        });
    }
    let days_left = if mode == "expiring" { 3 } else { 16 };
    let until = now + days_left * 86_400;
    let since = now - 140 * 86_400;
    let renew_on = mode != "expiring" && renew_active;
    json!({
        "api": 2,
        "premium": true,
        "premium_until": until,
        "star_since": since,
        "last_ended_at": Value::Null,
        "sources": [
            { "category": "paid", "ends_at": until, "renews": renew_on },
            { "category": "shared", "ends_at": until, "renews": false },
        ],
        "renewal": if renew_on {
            let relink = mode == "relink";
            json!({
                "at": until,
                "amount_minor": 299,
                "currency": "RUB",
                "period_days": 30,
                "method": if relink { "sbp" } else { "card_ru" },
                "trial": false,
                "relink": relink,
                "needs_confirm": false,
                "continue": if relink {
                    json!({
                        "mode": "bind_zero",
                        "method": "sbp",
                        "preserve_until": until,
                        "amount_minor": 0,
                        "currency": "RUB",
                    })
                } else {
                    Value::Null
                },
            })
        } else {
            Value::Null
        },
        "trial": {
            "available": false,
            "days": 3,
            "methods": [],
            "reason": Value::Null,
            "active": Value::Null,
        },
        "discord": {
            "discord_id": "900100200300400500",
            "username": "loli_sc",
            "global_name": "Loli",
            "avatar_url": Value::Null,
            "is_booster": false,
            "has_star_role": true,
            "linked_at": since,
            "updated_at": now - 3600,
        },
    })
}

pub fn offer_json(now: i64, show: bool) -> Value {
    if !show {
        return json!({ "api": 2, "offer": Value::Null });
    }
    json!({
        "api": 2,
        "offer": {
            "id": "offer_test_welcome",
            "plan_id": "m1",
            "price": { "RUB": 199, "USD": 249, "XTR": 150 },
            "list_price": { "RUB": 299, "USD": 399, "XTR": 250 },
            "currency": "RUB",
            "requires_bind": false,
            "grant_days": 30,
            "renews_at_price": { "RUB": 299, "USD": 399, "XTR": 250 },
            "ends_at": now + 18 * 3600,
            "proof": { "plays": 428, "days": 14 }
        }
    })
}

pub fn shared_json(now: i64, invite_seq: u32, removed: &[String]) -> Value {
    let members: Vec<Value> = [
        ("11", 2, now - 45 * 86_400, now - 15 * 86_400),
        ("12", 3, now - 22 * 86_400, now - 2 * 86_400),
        ("13", 4, now - 4 * 86_400, now + 10 * 86_400),
    ]
    .into_iter()
    .filter(|(id, _, _, _)| !removed.iter().any(|r| r == id))
    .map(|(id, seat, joined, removable)| {
        json!({
            "sc_user_id": id,
            "seat": seat,
            "joined_at": joined,
            "removable_at": removable,
        })
    })
    .collect();
    json!({
        "role": "owner",
        "owner": {
            "tier": "family",
            "seats": 6,
            "ends_at": now + 16 * 86_400,
            "invite_code": format!("STAR-FAM-{invite_seq:02}-2026"),
            "members": members,
        },
        "member_of": Value::Null,
    })
}

pub fn gifts_json(now: i64) -> Value {
    let gifts: Vec<Value> = (0..18)
        .map(|i| {
            let redeemed = i >= 6;
            json!({
                "order_id": format!("ord_gift_test_{i:02}"),
                "plan_id": if i % 3 == 0 { "m3" } else { "m1" },
                "period_days": if i % 3 == 0 { 90 } else { 30 },
                "code": format!("STAR-GIFT-{:04}-TEST", 1000 + i),
                "created_at": now - (i as i64 + 1) * 5 * 86_400,
                "redeemed": redeemed,
                "redeemed_at": if redeemed { json!(now - i as i64 * 2 * 86_400) } else { Value::Null },
            })
        })
        .collect();
    json!({ "gifts": gifts })
}

pub fn referral_json() -> Value {
    json!({
        "code": "LOLI-STAR-77",
        "invited": 4,
        "days_earned": 28,
        "bonus_days": 7,
        "cap": 10,
    })
}

pub fn binds_json(premium: bool) -> Value {
    let card_state = if premium { "linked" } else { "none" };
    json!({
        "api": 2,
        "methods": [
            { "method": "card_ru", "state": card_state, "can_link": true, "flow": "card_form" },
            { "method": "sbp", "state": "none", "can_link": true, "flow": "qr" },
        ],
        "trial": Value::Null,
    })
}

pub const PREVIEW_CARD_KEY: &str = "preview1:TSeJaOnqy2WJLm2+i8+qjdWLz4CSmuQNKg8v73D5CpA=";

pub fn bind_start_json(now: i64, method: &str) -> Value {
    if method == "card_ru" || method == "card_intl" {
        return json!({
            "api": 2,
            "state": "open",
            "session_id": 7002,
            "method": method,
            "flow": "card_form",
            "expires_at": now + 600,
            "qr": Value::Null,
            "runner": {
                "bundle": {
                    "contract": 2,
                    "serial": 10_000_000_100i64,
                    "not_after": 4_000_000_000i64,
                    "kid": "preview1",
                    "entry": "card_preview",
                    "flow": "card_form",
                    "allowed_hosts": ["acq.test"],
                    "page_hosts": ["acq.test"],
                    "script": "return { state = \"pending\" }",
                    "sig": "6qn22z6+EPuAP+qjPGC0HaQieKiTgpvfvQL4/e6ul09zsmZsgTZzKmz9ejGPR44ihkjU80c4eNy0a8ossXOHDg=="
                },
                "params": { "sid": "preview-card" }
            }
        });
    }
    json!({
        "api": 2,
        "state": "open",
        "session_id": 7001,
        "method": "sbp",
        "flow": "qr",
        "expires_at": now + 300,
        "qr": {
            "uri": "https://qr.nspk.ru/TEST-SBP-BIND-0000?bank=100000000000&crc=0000",
            "png": ""
        },
        "runner": Value::Null
    })
}

pub fn bind_step_json(tick: u64) -> Value {
    let qr = if tick.is_multiple_of(2) {
        json!({
            "uri": format!("https://qr.nspk.ru/TEST-SBP-BIND-{tick:04}?bank=100000000000&crc=0000"),
            "png": ""
        })
    } else {
        Value::Null
    };
    json!({
        "api": 2,
        "state": "pending",
        "reason": Value::Null,
        "qr": qr,
        "page_url": Value::Null,
        "trial": Value::Null,
        "trial_refused": Value::Null
    })
}
