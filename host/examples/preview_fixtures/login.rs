use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{SecondsFormat, Utc};
use sc_api::testing::{Hit, Reply};
use serde_json::{Value, json};

pub use super::updater::start_updater;

static OUTAGE_MODE: AtomicU8 = AtomicU8::new(0);
static QR_SEQ: AtomicU64 = AtomicU64::new(0);
static QR_POLLS: AtomicU64 = AtomicU64::new(0);
static LOGIN_POLLS: AtomicU64 = AtomicU64::new(0);

pub fn init_env() {
    let mode = match std::env::var("SCD_PREVIEW_OUTAGE").as_deref() {
        Ok("1" | "star_active" | "star_offer") => 1,
        Ok("2" | "all_down") => 2,
        _ => 0,
    };
    OUTAGE_MODE.store(mode, Ordering::Relaxed);
}

pub fn logged_out() -> bool {
    std::env::var("SCD_PREVIEW_LOGGED_OUT").is_ok_and(|v| v == "1")
}

pub fn auto_update() -> bool {
    std::env::var("SCD_PREVIEW_UPDATE").is_ok_and(|v| v == "1")
}

pub fn auto_outage() -> bool {
    OUTAGE_MODE.load(Ordering::Relaxed) > 0
}

pub fn seed_netcheck(root: &Path) {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(1_796_000_000_000);
    let ok_target = |id: &str,
                     node: Option<&str>,
                     host: &str,
                     ms: u32,
                     speed: u64,
                     route: Value| {
        json!({
            "id": id,
            "node": node,
            "host": host,
            "proxied": false,
            "system": { "addrs": ["188.165.221.195"], "ms": 4, "fail": null, "provider": null },
            "doh": { "addrs": ["188.165.221.195"], "ms": 18, "fail": null, "provider": "cloudflare" },
            "dns": "sane",
            "probe": { "addr": "188.165.221.195", "dnsMs": 4, "tcpMs": 14, "tlsMs": 22, "firstByteMs": 12, "status": 200, "fail": null, "certIssuer": null, "tcpTimestamps": null, "synRetrans": null },
            "dohProbe": null,
            "app": { "ok": true, "status": 200, "ms": ms, "fail": null },
            "ok": true,
            "cells": ["ok", "ok", "ok", "ok"],
            "totalMs": ms,
            "volume": { "host": host, "shape": "clear", "bytes": 524288, "ms": 180, "cut": false, "speed": speed },
            "route": route
        })
    };
    let svc = |name: &str, ms: u32| json!({ "service": name, "state": "ok", "probe": { "ok": true, "status": 200, "ms": ms, "fail": null } });
    let relay_route = json!({
        "services": [svc("api", 28), svc("stream", 34), svc("storage", 41), svc("chat", 22)],
        "upstreams": []
    });
    let report = json!({
        "reports": [{
            "version": 2,
            "atMs": now,
            "trigger": "manual",
            "reason": null,
            "durationMs": 840,
            "app": { "version": "9.1.0", "os": "macos", "arch": "aarch64", "install": "dmg" },
            "verdict": "ok",
            "hint": "none",
            "remote": "up",
            "internet": "online",
            "targets": [
                ok_target("relay", Some("fi1"), "fi1.relay.scnative.dev", 48, 4_820_000, relay_route.clone()),
                ok_target("relay", Some("nl1"), "nl1.relay.scnative.dev", 56, 4_240_000, relay_route),
                ok_target("pro", Some("p1"), "p1.pro.scnative.dev", 62, 3_910_000, Value::Null),
                ok_target("images", None, "images.scnative.dev", 39, 5_480_000, Value::Null),
                ok_target("soundCloud", None, "api-v2.soundcloud.com", 74, 3_150_000, Value::Null),
            ],
            "doh": [{ "provider": "cloudflare", "ok": true, "ms": 18, "fail": null }],
            "env": null,
            "probeMissing": false,
            "edge": { "pins": [], "pool": ["fi1", "nl1"], "pro": [] },
            "recent": [],
            "addrs": ["188.165.221.195"],
            "volume": { "host": "fi1.relay.scnative.dev", "shape": "clear", "bytes": 524288, "ms": 180, "cut": false, "speed": 4_820_000 },
            "relayVolume": [],
            "proVolume": [],
            "call": null
        }]
    });
    let _: sc_netcheck::model::NetReport =
        serde_json::from_value(report["reports"][0].clone()).expect("valid preview netcheck");
    let _ = fs::write(root.join("netcheck.json"), report.to_string());
}

pub fn answer_main(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or("");
    if path != "/__preview/outage" && OUTAGE_MODE.load(Ordering::Relaxed) >= 1 {
        return Reply::json(503, "{}");
    }
    super::answer(hit)
}

pub fn answer_login(hit: &Hit) -> Option<Reply> {
    let (path, query) = hit
        .path
        .split_once('?')
        .map_or((hit.path.as_str(), ""), |(p, q)| (p, q));
    match path {
        "/health" => {
            if OUTAGE_MODE.load(Ordering::Relaxed) >= 2 {
                Some(Reply::json(503, "{}"))
            } else {
                Some(Reply::json(200, r#"{"ok":true}"#))
            }
        }
        "/beacon" => Some(Reply::json(204, "")),
        "/verdict" => {
            let role = if OUTAGE_MODE.load(Ordering::Relaxed) >= 1 {
                "down"
            } else {
                "operational"
            };
            Some(Reply::json(
                200,
                &json!({ "roles": { "main": role } }).to_string(),
            ))
        }
        "/__preview/outage" => {
            let mode = query
                .split('&')
                .find_map(|p| p.strip_prefix("mode="))
                .and_then(|v| v.parse::<u8>().ok())
                .unwrap_or(0);
            OUTAGE_MODE.store(mode, Ordering::Relaxed);
            Some(Reply::json(200, &json!({ "mode": mode }).to_string()))
        }
        "/auth/x" => Some(Reply::json(404, "{}")),
        p if p.starts_with("/chat/") => Some(Reply::json(404, "{}")),
        "/auth/login" => {
            LOGIN_POLLS.store(0, Ordering::Relaxed);
            Some(Reply::json(
                200,
                &json!({
                    "url": "https://soundcloud.com/connect?preview=1",
                    "loginRequestId": "login-req-preview-1"
                })
                .to_string(),
            ))
        }
        "/auth/login/status" => {
            let n = LOGIN_POLLS.fetch_add(1, Ordering::Relaxed);
            let step = if std::env::var("SCD_PREVIEW_LOGIN_STEPS").is_ok_and(|v| v == "1") {
                match n % 4 {
                    1 => Some("token"),
                    2 => Some("extract"),
                    3 => Some("finalizing"),
                    _ => None,
                }
            } else {
                None
            };
            Some(Reply::json(
                200,
                &json!({ "status": "pending", "step": step }).to_string(),
            ))
        }
        "/auth/link/create" => {
            let seq = QR_SEQ.fetch_add(1, Ordering::Relaxed) + 1;
            QR_POLLS.store(0, Ordering::Relaxed);
            let ttl = std::env::var("SCD_PREVIEW_QR_TTL_SECS")
                .ok()
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(180);
            let expires = (Utc::now() + chrono::Duration::seconds(ttl))
                .to_rfc3339_opts(SecondsFormat::Millis, true);
            Some(Reply::json(
                200,
                &json!({
                    "linkRequestId": format!("qr-req-{seq}"),
                    "claimToken": format!("preview-claim-{seq:02}-9f3a7c2e4b8d1056a2c4"),
                    "expiresAt": expires
                })
                .to_string(),
            ))
        }
        "/auth/link/status" => {
            let polls = QR_POLLS.fetch_add(1, Ordering::Relaxed) + 1;
            let renew = std::env::var("SCD_PREVIEW_QR_RENEW").is_ok_and(|v| v == "1");
            let status = if renew && polls >= 2 {
                "expired"
            } else {
                "pending"
            };
            Some(Reply::json(
                200,
                &json!({ "status": status, "mode": "pull" }).to_string(),
            ))
        }
        "/auth/mobile/link" => Some(Reply::json(
            200,
            &json!({
                "id": "mob-link-preview-1",
                "url": "https://soundcloud.com/connect?mobile=preview",
                "account": {
                    "username": "loli",
                    "avatarUrl": "https://i1.sndcdn.com/artworks-nightcall-t200x200.png"
                }
            })
            .to_string(),
        )),
        "/auth/mobile/link/status" => Some(Reply::json(200, r#"{"status":"pending"}"#)),
        "/auth/mobile/link/callback" | "/auth/mobile" => Some(Reply::json(200, "{}")),
        "/me/mobile/uq" => Some(Reply::json(
            200,
            &json!({
                "available": true,
                "linked": true,
                "status": "active",
                "plan": "high_tier",
                "planSeenAt": "2026-12-01T10:00:00Z",
                "uqOptIn": true
            })
            .to_string(),
        )),
        _ => None,
    }
}
