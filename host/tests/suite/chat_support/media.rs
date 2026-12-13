use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use image::{ImageFormat, Rgb, RgbImage};
use sc_app::Change;
use sc_chat::api::wire::b64;
use sc_chat::crypto::{Ck, MessageAt};
use sc_chat::envelope::{Content, Post, seal};
use sc_chat::media::prepare_image;
use sc_chat::testkit::{PEER, PEER_DEVICE, START_MS};
use sc_chat::{ConvId, MessageClass, RichText};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Notify;
use tokio::sync::broadcast::Receiver;
use uuid::Uuid;

use super::feed::{CK, client};

pub const QUOTA: u64 = 1_073_741_824;

pub fn storage_items_json(cid: ConvId, count: u128) -> Value {
    let items: Vec<Value> = (1..=count)
        .map(|n| {
            json!({
                "id": Uuid::from_u128(0x5200 + n),
                "kind": "image",
                "conversation_id": cid,
                "thumb_id": null,
                "bytes": 2_000 * n,
                "status": "attached",
                "chats": 1,
                "created_at": START_MS - (n as i64) * 1_000,
            })
        })
        .collect();
    json!({ "items": items, "next_cursor": null })
}

pub fn storage_usage_json(cid: ConvId, files: u32) -> Value {
    json!({
        "bytes": 3_660_000u64,
        "reserved": 0,
        "quota": QUOTA,
        "files": files,
        "conversations": [{ "conversation_id": cid, "bytes": 3_660_000u64, "files": files, "gone": false }]
    })
}

pub fn test_png() -> Vec<u8> {
    let mut img = RgbImage::new(64, 48);
    for (x, y, px) in img.enumerate_pixels_mut() {
        *px = Rgb([(x * 3) as u8, (y * 4) as u8, ((x + y) * 2) as u8]);
    }
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImageFormat::Png).unwrap();
    buf.into_inner()
}

pub fn photo_post(conv_id: ConvId, seq: i64, media_id: Uuid) -> Value {
    let mut att = prepare_image(&test_png()).unwrap().attachment;
    att.media_id = media_id.to_string();
    if let Some(t) = att.thumb.as_mut() {
        t.media_id = Uuid::from_u128(media_id.as_u128() + 0x1000).to_string();
    }
    let post = Post {
        text: RichText {
            text: String::new(),
            spans: Vec::new(),
        },
        reply_to: None,
        mentions: Vec::new(),
        embeds: Vec::new(),
        attachments: vec![att],
        forwarded_from: None,
        webhook: None,
    };
    let at = MessageAt {
        conversation_id: conv_id,
        epoch: 1,
        sender_device: PEER_DEVICE,
        client_id: client(seq),
        class: MessageClass::Post,
    };
    let sealed = seal(&Ck::from_bytes(CK), &at, &Content::Post(post)).unwrap();
    json!({
        "seq": seq,
        "client_id": client(seq),
        "sender": PEER,
        "sender_device": PEER_DEVICE,
        "class": "post",
        "epoch": 1,
        "target_seq": null,
        "body": b64::encode(&sealed),
        "ts": START_MS + seq * 1000,
        "expires_at": null,
    })
}

pub fn collect_keys(bus: &mut Receiver<Change>) -> Vec<String> {
    let mut out = Vec::new();
    while let Ok(change) = bus.try_recv() {
        if let Change::Slice(slice) = change {
            out.push(slice.key.to_string());
        }
    }
    out
}

pub fn reserve_answer(bucket: &HoldBucket, media_id: Uuid, thumb_id: Uuid) -> Value {
    json!({
        "id": media_id,
        "put": { "url": format!("{}/obj/{media_id}", bucket.base), "headers": {} },
        "thumb": { "id": thumb_id, "put": { "url": format!("{}/obj/{thumb_id}", bucket.base), "headers": {} } },
        "expires_in_s": 300,
        "used": 1_024,
        "quota": QUOTA,
    })
}

pub fn commit_answer(media_id: Uuid) -> Value {
    json!({ "id": media_id, "bytes": 4_096, "used": 5_120, "quota": QUOTA })
}

pub fn is_media_key(k: &str) -> bool {
    k.starts_with("chat_upload:")
        || k == "ui.chat_upload_index"
        || k == "ui.chat_media_overlays"
        || k.starts_with("ui.chat_storage_")
}

pub fn attach_raw(cid: ConvId, name: &str) -> sc_rpc::Raw {
    sc_rpc::Raw {
        body: bytes::Bytes::from(test_png()),
        headers: vec![
            ("x-chat-conv".into(), cid.to_string()),
            ("x-chat-name".into(), name.into()),
        ],
    }
}

pub struct HoldBucket {
    pub base: String,
    pub hold: Arc<AtomicBool>,
    pub release: Arc<Notify>,
    pub done_puts: Arc<AtomicUsize>,
}

impl HoldBucket {
    pub async fn start() -> Self {
        let hold = Arc::new(AtomicBool::new(true));
        let release = Arc::new(Notify::new());
        let done_puts = Arc::new(AtomicUsize::new(0));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let (h2, r2, p2) = (hold.clone(), release.clone(), done_puts.clone());
        tokio::spawn(async move {
            while let Ok((mut s, _)) = listener.accept().await {
                let (h, r, p) = (h2.clone(), r2.clone(), p2.clone());
                tokio::spawn(async move {
                    let mut raw = Vec::new();
                    let mut buf = [0u8; 4096];
                    let head_end = loop {
                        if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                            break pos;
                        }
                        let Ok(n) = s.read(&mut buf).await else {
                            return;
                        };
                        if n == 0 {
                            return;
                        }
                        raw.extend_from_slice(&buf[..n]);
                    };
                    let len = String::from_utf8_lossy(&raw[..head_end])
                        .lines()
                        .skip(1)
                        .filter_map(|l| l.split_once(':'))
                        .find(|(k, _)| k.trim().eq_ignore_ascii_case("content-length"))
                        .and_then(|(_, v)| v.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    let mut got = raw.len().saturating_sub(head_end + 4);
                    while got < len {
                        let Ok(n) = s.read(&mut buf).await else {
                            return;
                        };
                        if n == 0 {
                            break;
                        }
                        got += n;
                    }
                    if h.load(Ordering::SeqCst) {
                        r.notified().await;
                    }
                    let _ = s
                        .write_all(
                            b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
                        )
                        .await;
                    p.fetch_add(1, Ordering::SeqCst);
                });
            }
        });
        Self {
            base,
            hold,
            release,
            done_puts,
        }
    }
}
