use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

pub use super::star_data::{PREVIEW_CARD_KEY, PreviewPayWindow};
use super::star_data::{
    bind_start_json, bind_step_json, binds_json, gifts_json, offer_json, plans_json, referral_json,
    shared_json, subscription_json,
};

struct StarState {
    renew_active: bool,
    invite_seq: u32,
    removed_members: Vec<String>,
    last_order: Option<Value>,
}

fn state() -> &'static Mutex<StarState> {
    static STATE: OnceLock<Mutex<StarState>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(StarState {
            renew_active: true,
            invite_seq: 1,
            removed_members: Vec::new(),
            last_order: None,
        })
    })
}

static ORDER_SEQ: AtomicU64 = AtomicU64::new(1);
static BIND_STEP_SEQ: AtomicU64 = AtomicU64::new(0);

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(1_796_000_000)
}

fn mode() -> String {
    std::env::var("SCD_PREVIEW_STAR")
        .unwrap_or_else(|_| "premium".to_string())
        .trim()
        .to_lowercase()
}

pub fn is_premium_mode() -> bool {
    mode() != "free"
}

pub fn seed_rpcs() -> Vec<(&'static str, Value)> {
    vec![
        ("pay.refresh_subscription", json!(null)),
        ("pay.refresh_offer", json!(null)),
        ("pay.refresh_plans", json!(null)),
        ("pay.refresh_binds", json!(null)),
        ("pay.refresh_shared", json!(null)),
    ]
}

pub fn answer_star(hit: &Hit) -> Option<Reply> {
    let (path, qs) = hit.path.split_once('?').unwrap_or((&hit.path, ""));
    let now = now_secs();
    let m = mode();
    match (hit.method.as_str(), path) {
        ("GET", "/api/plans") => Some(Reply::json(200, &plans_json().to_string())),
        ("GET", "/api/me/subscription") => {
            let renew = state().lock().unwrap().renew_active;
            Some(Reply::json(
                200,
                &subscription_json(now, &m, renew).to_string(),
            ))
        }
        ("GET", "/api/me/offer") => {
            let show = m == "free" || std::env::var("SCD_PREVIEW_OFFER").is_ok_and(|v| v == "1");
            Some(Reply::json(200, &offer_json(now, show).to_string()))
        }
        ("POST", p) if p.starts_with("/api/me/offer/") && p.ends_with("/shown") => {
            let show = m == "free" || std::env::var("SCD_PREVIEW_OFFER").is_ok_and(|v| v == "1");
            Some(Reply::json(200, &offer_json(now, show).to_string()))
        }
        ("POST", p) if p.starts_with("/api/me/offer/") => Some(Reply::json(200, r#"{"api":2}"#)),
        ("GET", "/api/binds") => Some(Reply::json(200, &binds_json(is_premium_mode()).to_string())),
        ("POST", "/api/binds/start") => {
            BIND_STEP_SEQ.store(0, Ordering::Relaxed);
            let req: Value = serde_json::from_str(&hit.body).unwrap_or_default();
            let method = req.get("method").and_then(Value::as_str).unwrap_or("sbp");
            Some(Reply::json(200, &bind_start_json(now, method).to_string()))
        }
        ("POST", "/api/binds/step") => {
            let tick = BIND_STEP_SEQ.fetch_add(1, Ordering::Relaxed) + 1;
            Some(Reply::json(200, &bind_step_json(tick).to_string()))
        }
        ("POST", "/api/binds/cancel" | "/api/binds/remove") => {
            Some(Reply::json(200, &binds_json(is_premium_mode()).to_string()))
        }
        ("POST", "/api/checkout") | ("POST", "/api/subscription/continue") => {
            Some(Reply::json(200, &checkout_json(now, &hit.body).to_string()))
        }
        ("GET", p) if p.starts_with("/api/orders/") => {
            Some(Reply::json(200, &order_poll_json(now, p).to_string()))
        }
        ("POST", "/api/subscription/cancel") => {
            state().lock().unwrap().renew_active = false;
            Some(Reply::json(
                200,
                &json!({ "api": 2, "ok": true, "premium_until": now + 16 * 86_400 }).to_string(),
            ))
        }
        ("POST", "/api/redeem") => Some(redeem_reply(now, &hit.body)),
        ("GET", "/api/shared") => {
            let st = state().lock().unwrap();
            Some(Reply::json(
                200,
                &shared_json(now, st.invite_seq, &st.removed_members).to_string(),
            ))
        }
        ("GET", "/api/shared/preview") => {
            let tier = if qs.contains("tier=family") {
                "family"
            } else {
                "duo"
            };
            Some(Reply::json(
                200,
                &json!({
                    "tier": tier,
                    "from_personal_days": 16,
                    "from_plan_days": 30,
                    "carry_days": 8,
                    "ends_at": now + 38 * 86_400,
                })
                .to_string(),
            ))
        }
        ("POST", "/api/shared/invite") => {
            let mut st = state().lock().unwrap();
            st.invite_seq += 1;
            let code = format!("STAR-FAM-{:02}-2026", st.invite_seq);
            Some(Reply::json(
                200,
                &json!({ "invite_code": code }).to_string(),
            ))
        }
        ("POST", "/api/shared/remove") => {
            if let Ok(v) = serde_json::from_str::<Value>(&hit.body)
                && let Some(member) = v.get("member").and_then(Value::as_str)
            {
                state()
                    .lock()
                    .unwrap()
                    .removed_members
                    .push(member.to_string());
            }
            Some(Reply::json(200, "{}"))
        }
        ("POST", "/api/shared/leave") => Some(Reply::json(200, "{}")),
        ("POST", "/api/shared/join") => Some(Reply::json(
            200,
            &json!({ "owner_sc_user_id": "11", "tier": "duo", "ends_at": now + 28 * 86_400 })
                .to_string(),
        )),
        ("GET", "/api/me/gifts") => Some(Reply::json(200, &gifts_json(now).to_string())),
        ("GET", "/api/me/referral") => Some(Reply::json(200, &referral_json().to_string())),
        ("POST", "/api/referral/check") => Some(check_ref_reply(&hit.body)),
        _ => None,
    }
}

fn checkout_json(now: i64, raw: &str) -> Value {
    let req: Value = serde_json::from_str(raw).unwrap_or_default();
    let method = req.get("method").and_then(Value::as_str).unwrap_or("sbp");
    let plan_id = req.get("plan_id").and_then(Value::as_str).unwrap_or("m1");
    let tier = req.get("tier").and_then(Value::as_str).unwrap_or("solo");
    let recurring = req
        .get("recurring")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let gift = req.get("gift").and_then(Value::as_bool).unwrap_or(false);
    let seq = ORDER_SEQ.fetch_add(1, Ordering::Relaxed);
    let order_id = format!("ord_test_{method}_{seq}");
    let (currency, amount_minor) = match method {
        "stars" => ("XTR", 250),
        "card_intl" | "crypto" | "crypto_tg" => ("USD", 399),
        _ => (
            "RUB",
            match plan_id {
                "m12" => 2_390,
                "m3" => 749,
                _ => 299,
            },
        ),
    };
    let action = if method == "sbp" {
        let uri =
            format!("https://qr.nspk.ru/TEST-ORDER-{seq:04}?sum={amount_minor}&cur=RUB&crc=TEST");
        json!({ "type": "qr", "qr": uri, "url": uri })
    } else {
        json!({ "type": "open", "url": format!("https://pay.test.invalid/checkout/{order_id}"), "alt": [] })
    };
    let order = json!({
        "api": 2,
        "order_id": order_id,
        "status": "pending",
        "reason": Value::Null,
        "method": method,
        "plan_id": plan_id,
        "tier": tier,
        "amount_minor": amount_minor,
        "currency": currency,
        "recurring": recurring,
        "gift": gift,
        "gift_code": Value::Null,
        "expires_at": now + 600,
        "paid_at": Value::Null,
        "granted_at": Value::Null,
        "premium_until": now + 30 * 86_400,
        "action": action,
    });
    state().lock().unwrap().last_order = Some(order.clone());
    order
}

fn order_poll_json(now: i64, path: &str) -> Value {
    if let Some(order) = state().lock().unwrap().last_order.clone() {
        return order;
    }
    let id = path.trim_start_matches("/api/orders/");
    json!({
        "api": 2,
        "order_id": id,
        "status": "pending",
        "reason": Value::Null,
        "method": "sbp",
        "plan_id": "m1",
        "tier": "solo",
        "amount_minor": 299,
        "currency": "RUB",
        "recurring": false,
        "gift": false,
        "gift_code": Value::Null,
        "expires_at": now + 600,
        "paid_at": Value::Null,
        "granted_at": Value::Null,
        "premium_until": now + 30 * 86_400,
        "action": {
            "type": "qr",
            "qr": "https://qr.nspk.ru/TEST-ORDER-POLL?sum=29900&cur=RUB&crc=TEST",
            "url": "https://qr.nspk.ru/TEST-ORDER-POLL"
        }
    })
}

fn redeem_reply(now: i64, raw: &str) -> Reply {
    let req: Value = serde_json::from_str(raw).unwrap_or_default();
    let code = req
        .get("code")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_uppercase();
    if code == "USED-CODE" {
        return Reply::json(409, r#"{"error":"already_used"}"#);
    }
    if code.starts_with("STAR-TEST") || code == "TEST-PASS-2026" {
        return Reply::json(
            200,
            &json!({ "ok": true, "plan_id": "m1", "period_days": 30, "premium_until": now + 46 * 86_400 })
                .to_string(),
        );
    }
    Reply::json(404, r#"{"error":"invalid_code"}"#)
}

fn check_ref_reply(raw: &str) -> Reply {
    let req: Value = serde_json::from_str(raw).unwrap_or_default();
    let code = req
        .get("code")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_uppercase();
    if code == "FRIEND-77" || code.starts_with("STAR-") {
        Reply::json(200, r#"{"bonus_days":7}"#)
    } else {
        Reply::json(404, r#"{"error":"not_found"}"#)
    }
}
