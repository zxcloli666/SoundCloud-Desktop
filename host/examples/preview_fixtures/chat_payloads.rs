use sc_chat::api::wire::b64;
use sc_chat::crypto::{Ck, MessageAt, seal_message};
use sc_chat::sc_chat_wire::prost::Message as _;
use sc_chat::sc_chat_wire::proto::{Header, InnerResponse};
use sc_chat::sc_chat_wire::random_bytes;
use sc_chat::sc_chat_wire::seal::OpenedRequest;
use sc_chat::store::SyncState;
use sc_chat::testkit::fixtures::{device as device_json, text};
use sc_chat::testkit::{DEVICE, ME, PEER_DEVICE};
use sc_chat::{ConvId, DEVICE_AGE_RULE_MS, DeviceId, MessageClass, Millis};
use sc_chat_app::Chat;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use uuid::Uuid;

use super::chat_data::{build_seed, now_ms};
use super::chat_storage_rows::seed_messages as seed_storage_messages;

pub const CK: [u8; 32] = [7; 32];
pub const INC: Uuid = Uuid::from_u128(0x1c);

pub fn sealed_post(conv: ConvId, seq: i64, sender: &str, body: &str, ts: Millis) -> Value {
    let client_id = Uuid::from_u128(0x9000 + seq as u128);
    let at = MessageAt {
        conversation_id: conv,
        epoch: 1,
        sender_device: PEER_DEVICE,
        client_id,
        class: MessageClass::Post,
    };
    let sealed = seal_message(&Ck::from_bytes(CK), &at, &text(body)).unwrap();
    json!({
        "seq": seq,
        "client_id": client_id,
        "sender": sender,
        "sender_device": PEER_DEVICE,
        "class": "post",
        "epoch": 1,
        "target_seq": null,
        "body": b64::encode(&sealed),
        "ts": ts,
        "expires_at": null,
    })
}

pub fn current_device_json(now: Millis) -> Value {
    let old = now - DEVICE_AGE_RULE_MS - 3_600_000 * 24 * 12;
    let mut cur = device_json(DEVICE, old, true, true);
    cur["name"] = json!("MacBook Pro 16");
    cur["platform"] = json!("macos");
    cur["app_version"] = json!("9.1.0");
    cur["last_seen_at"] = json!(now);
    cur
}

pub fn waiting_device_json(now: Millis) -> Value {
    let young = now - 3_600_000 * 6;
    let mut wait = device_json(DeviceId::from_u128(0x20), young, false, false);
    wait["name"] = json!("iPhone 16 Pro");
    wait["platform"] = json!("ios");
    wait["app_version"] = json!("9.1.0");
    wait["last_seen_at"] = json!(now - 120_000);
    wait
}

pub fn devices_json(now: Millis) -> Value {
    let old = now - DEVICE_AGE_RULE_MS - 3_600_000 * 24 * 14;
    let mut active = device_json(DeviceId::from_u128(0x30), old, true, false);
    active["name"] = json!("Studio Desktop");
    active["platform"] = json!("windows");
    active["app_version"] = json!("9.0.4");
    active["last_seen_at"] = json!(now - 3_600_000 * 3);

    let mut revoked = device_json(
        DeviceId::from_u128(0x40),
        old - 86_400_000 * 20,
        true,
        false,
    );
    revoked["name"] = json!("Old Linux Laptop");
    revoked["platform"] = json!("linux");
    revoked["app_version"] = json!("8.8.1");
    revoked["status"] = json!("revoked");
    revoked["last_seen_at"] = json!(now - 86_400_000 * 11);

    json!([
        current_device_json(now),
        waiting_device_json(now),
        active,
        revoked
    ])
}

pub fn default_settings_json(now: Millis) -> Value {
    json!({
        "dm_policy": "everyone",
        "read_receipts": true,
        "typing": true,
        "presence_share": true,
        "restricted_until": null,
        "restriction_scope": [],
        "blocked": [
            {
                "user_id": "980",
                "username": "Spam Bot 42",
                "avatar_url": null,
                "at": now - 86_400_000 * 4
            },
            {
                "user_id": "981",
                "username": "Loud Promo Account",
                "avatar_url": null,
                "at": now - 86_400_000 * 9
            }
        ]
    })
}

pub fn config_json(now: Millis) -> Value {
    json!({
        "enabled": true,
        "access": "all",
        "send_paused": false,
        "hold_max_ms": 20_000,
        "server_now": now,
        "incarnation": "00000000-0000-0000-0000-000000000000",
        "ock_current": 1,
        "limits": {
            "text_max": 4096,
            "embeds_max": 3,
            "group_members_max": 200,
            "devices_max": 10,
            "envelope_max": 65_536,
            "disappearing_ttls": [3_600, 86_400, 604_800],
        },
        "user_id": ME,
        "media": {
            "uploads": true,
            "star": true,
            "quota": 1_073_741_824,
            "used": 148_900_000,
            "limits": {
                "image_max_bytes": 10_485_760,
                "thumb_max_bytes": 524_288,
                "avatar_max_bytes": 2_097_152,
                "album_max": 10,
                "room_album_max": 4,
                "restore_window_s": 30,
            },
        },
    })
}

pub async fn read_http_body(socket: &mut TcpStream) -> Option<Vec<u8>> {
    let mut raw = Vec::new();
    let mut buf = [0u8; 8192];
    let end = loop {
        if let Some(at) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
        let n = socket.read(&mut buf).await.ok()?;
        if n == 0 {
            return None;
        }
        raw.extend_from_slice(&buf[..n]);
    };
    let head = String::from_utf8_lossy(&raw[..end]);
    let length = head
        .split("\r\n")
        .skip(1)
        .filter_map(|line| line.split_once(':'))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.trim().parse::<usize>().ok())
        .unwrap_or(0);
    let mut body = raw[end + 4..].to_vec();
    while body.len() < length {
        let n = socket.read(&mut buf).await.ok()?;
        if n == 0 {
            return None;
        }
        body.extend_from_slice(&buf[..n]);
    }
    body.truncate(length);
    Some(body)
}

pub async fn peer_closed(socket: &mut TcpStream) {
    let mut byte = [0u8; 1];
    loop {
        match socket.read(&mut byte).await {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
    }
}

pub fn ok_json(value: Value) -> (u16, Vec<u8>) {
    (200, serde_json::to_vec(&value).unwrap())
}

pub fn err_json(status: u16, code: &str) -> (u16, Vec<u8>) {
    (
        status,
        serde_json::to_vec(&json!({ "error": code })).unwrap(),
    )
}

pub async fn write_http(socket: &mut TcpStream, status: u16, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {status} OK\r\ncontent-type: application/octet-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    );
    let _ = socket.write_all(head.as_bytes()).await;
    let _ = socket.write_all(body).await;
    let _ = socket.shutdown().await;
}

pub async fn write_sealed(
    socket: &mut TcpStream,
    opened: &OpenedRequest,
    status: u16,
    body: Vec<u8>,
) {
    let resp = InnerResponse {
        status: u32::from(status),
        headers: vec![Header {
            name: "content-type".to_owned(),
            value: "application/json".to_owned(),
        }],
        body,
    };
    let sealed = opened
        .response_key
        .seal(&opened.enc, random_bytes().unwrap(), &resp.encode_to_vec())
        .unwrap();
    write_http(socket, 200, &sealed).await;
}

pub fn seed_chat_store(chat: &Chat) -> bool {
    let Some(core) = chat.runtime().core() else {
        return false;
    };
    let mut bundle = build_seed(now_ms());
    seed_storage_messages(now_ms(), &mut bundle.messages);
    let _ = core.store.set_sync_state(SyncState {
        pos: 0,
        inc: Some(INC),
    });
    let _ = core.store.put_users(&bundle.users);
    let _ = core.store.put_conversations(&bundle.convs);
    let _ = core.store.put_messages(&bundle.messages);
    for conv in &bundle.convs {
        let _ = core.store.put_ck(conv.id, 1, &Ck::from_bytes(CK));
    }
    let _ = core.sync.load_tally();
    true
}
