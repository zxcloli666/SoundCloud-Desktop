use std::collections::BTreeMap;
use std::sync::Mutex;

use sc_chat::envelope::Post;
use sc_chat::store::StoredMessage;
use sc_chat::testkit::ME;
use sc_chat::{ConvId, Millis};
use serde_json::{Value, json};
use uuid::Uuid;

use super::chat_data::conv_id;
use super::chat_media::{MediaBucket, STORAGE_ITEM_COUNT, attachment_for, media_uuid, thumb_uuid};
use super::chat_thread_data::{make_post, plain};

pub const STORAGE_QUOTA: u64 = 1_073_741_824;
const GONE_CONV_ID: u128 = 0x9999;

#[derive(Clone)]
struct StoredRow {
    id: Uuid,
    thumb_id: Uuid,
    conv: ConvId,
    bytes: u64,
    chats: u32,
    at: Millis,
    deleted: bool,
}

pub struct StorageFixture {
    rows: Mutex<Vec<StoredRow>>,
}

impl StorageFixture {
    pub fn new(now: Millis) -> Self {
        let convs = [
            conv_id(2),
            conv_id(4),
            conv_id(5),
            conv_id(6),
            conv_id(8),
            ConvId::from_u128(GONE_CONV_ID),
        ];
        let mut rows = Vec::with_capacity(STORAGE_ITEM_COUNT);
        for i in 1..=STORAGE_ITEM_COUNT {
            let conv = if i <= 8 {
                conv_id(1)
            } else {
                convs[(i - 9) % convs.len()]
            };
            let bytes = 48_000 + ((i as u64 * 7_919) % 420_000);
            let chats = if i % 7 == 0 {
                3
            } else if i % 4 == 0 {
                2
            } else {
                1
            };
            rows.push(StoredRow {
                id: media_uuid(i),
                thumb_id: thumb_uuid(i),
                conv,
                bytes,
                chats,
                at: now - (i as i64) * 35_000,
                deleted: false,
            });
        }
        Self {
            rows: Mutex::new(rows),
        }
    }

    pub fn handle_route(
        &self,
        method: &str,
        path: &str,
        body: &[u8],
        bucket: &MediaBucket,
    ) -> Option<(u16, Vec<u8>)> {
        let (clean, qs) = path.split_once('?').unwrap_or((path, ""));
        match (method, clean) {
            ("GET", "/chat/media/usage") => Some(ok(self.usage_json())),
            ("GET", "/chat/media/mine") => Some(ok(self.mine_json(qs))),
            ("POST", "/chat/media/delete") => Some(ok(self.delete_json(body))),
            ("POST", "/chat/media/restore") => Some(ok(self.restore_json(body))),
            ("POST", "/chat/media/urls") => Some(ok(self.urls_json(body, bucket))),
            ("POST", "/chat/media/reserve") => Some(ok(self.reserve_json(body, bucket))),
            ("POST", p) if p.starts_with("/chat/media/") && p.ends_with("/commit") => {
                let raw = p
                    .trim_start_matches("/chat/media/")
                    .trim_end_matches("/commit");
                let id = Uuid::parse_str(raw).unwrap_or_else(|_| Uuid::new_v4());
                let (used, quota) = self.totals();
                Some(ok(json!({
                    "id": id,
                    "bytes": 64_000u64,
                    "used": used,
                    "quota": quota,
                })))
            }
            _ => None,
        }
    }

    fn totals(&self) -> (u64, u64) {
        let rows = self.rows.lock().unwrap();
        let used: u64 = rows.iter().filter(|r| !r.deleted).map(|r| r.bytes).sum();
        (used, STORAGE_QUOTA)
    }

    fn usage_json(&self) -> Value {
        let rows = self.rows.lock().unwrap();
        let mut by_conv: BTreeMap<ConvId, (u64, u32)> = BTreeMap::new();
        let mut bytes = 0u64;
        let mut files = 0u32;
        for row in rows.iter().filter(|r| !r.deleted) {
            bytes += row.bytes;
            files += 1;
            let entry = by_conv.entry(row.conv).or_insert((0, 0));
            entry.0 += row.bytes;
            entry.1 += 1;
        }
        let mut conversations: Vec<Value> = by_conv
            .into_iter()
            .map(|(cid, (b, f))| {
                json!({
                    "conversation_id": cid,
                    "bytes": b,
                    "files": f,
                    "gone": cid == ConvId::from_u128(GONE_CONV_ID),
                })
            })
            .collect();
        conversations.sort_by_key(|a| std::cmp::Reverse(a["bytes"].as_u64()));
        json!({ "bytes": bytes, "reserved": 2_400_000u64, "quota": STORAGE_QUOTA, "files": files, "conversations": conversations })
    }

    fn mine_json(&self, qs: &str) -> Value {
        let mut order = "new";
        let mut conv_filter: Option<ConvId> = None;
        for pair in qs.split('&') {
            if let Some(v) = pair.strip_prefix("order=") {
                order = v;
            } else if let Some(v) = pair.strip_prefix("conversation_id=") {
                conv_filter = ConvId::parse_str(v).ok();
            }
        }
        let rows = self.rows.lock().unwrap();
        let mut list: Vec<&StoredRow> = rows
            .iter()
            .filter(|r| !r.deleted && conv_filter.is_none_or(|c| r.conv == c))
            .collect();
        match order {
            "old" => list.sort_by_key(|r| r.at),
            "big" => list.sort_by_key(|r| (std::cmp::Reverse(r.bytes), std::cmp::Reverse(r.at))),
            _ => list.sort_by_key(|r| std::cmp::Reverse(r.at)),
        }
        let items: Vec<Value> = list
            .into_iter()
            .map(|r| {
                json!({
                    "id": r.id, "kind": "image", "conversation_id": r.conv,
                    "thumb_id": r.thumb_id, "bytes": r.bytes, "status": "attached",
                    "chats": r.chats, "created_at": r.at,
                })
            })
            .collect();
        json!({ "items": items, "next_cursor": null })
    }

    fn delete_json(&self, body: &[u8]) -> Value {
        let (all, ids) = parse_selection(body);
        let mut rows = self.rows.lock().unwrap();
        let mut deleted = 0u32;
        let mut freed = 0u64;
        for row in rows.iter_mut() {
            if !row.deleted && (all || ids.contains(&row.id)) {
                row.deleted = true;
                deleted += 1;
                freed += row.bytes;
            }
        }
        let used: u64 = rows.iter().filter(|r| !r.deleted).map(|r| r.bytes).sum();
        json!({ "deleted": deleted, "freed": freed, "used": used, "quota": STORAGE_QUOTA })
    }

    fn restore_json(&self, body: &[u8]) -> Value {
        let (all, ids) = parse_selection(body);
        let mut rows = self.rows.lock().unwrap();
        let mut restored = 0u32;
        for row in rows.iter_mut() {
            if row.deleted && (all || ids.contains(&row.id)) {
                row.deleted = false;
                restored += 1;
            }
        }
        let used: u64 = rows.iter().filter(|r| !r.deleted).map(|r| r.bytes).sum();
        json!({ "restored": restored, "missed": 0, "used": used, "quota": STORAGE_QUOTA })
    }

    fn urls_json(&self, body: &[u8], bucket: &MediaBucket) -> Value {
        let parsed: Value = serde_json::from_slice(body).unwrap_or_default();
        let ids = parsed["ids"].as_array().cloned().unwrap_or_default();
        let items: Vec<Value> = ids
            .into_iter()
            .filter_map(|v| v.as_str().and_then(|s| Uuid::parse_str(s).ok()))
            .map(|id| {
                json!({
                    "state": "ok",
                    "id": id,
                    "url": bucket.url(id),
                })
            })
            .collect();
        json!({ "expires_in_s": 900, "items": items })
    }

    fn reserve_json(&self, body: &[u8], bucket: &MediaBucket) -> Value {
        let parsed: Value = serde_json::from_slice(body).unwrap_or_default();
        let has_thumb = parsed
            .get("thumb_bytes")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            > 0;
        let id = Uuid::new_v4();
        let thumb_id = has_thumb.then(Uuid::new_v4);
        let (used, quota) = self.totals();
        let mut res = json!({
            "id": id,
            "put": { "url": bucket.url(id), "headers": {} },
            "expires_in_s": 300,
            "used": used,
            "quota": quota,
        });
        if let Some(tid) = thumb_id {
            res["thumb"] = json!({ "id": tid, "put": { "url": bucket.url(tid), "headers": {} } });
        }
        res
    }
}

pub fn seed_storage_key_messages(now: Millis, out: &mut Vec<StoredMessage>) {
    let convs = [
        conv_id(2),
        conv_id(4),
        conv_id(5),
        conv_id(6),
        conv_id(8),
        ConvId::from_u128(GONE_CONV_ID),
    ];
    let mut by_conv: BTreeMap<ConvId, Vec<usize>> = BTreeMap::new();
    for i in 9..=STORAGE_ITEM_COUNT {
        by_conv
            .entry(convs[(i - 9) % convs.len()])
            .or_default()
            .push(i);
    }
    for (conv, indices) in by_conv {
        for (seq, chunk) in (50_000i64..).zip(indices.chunks(10)) {
            let attachments = chunk.iter().map(|&n| attachment_for(n)).collect();
            let first = chunk[0];
            out.push(make_post(
                conv,
                seq,
                ME,
                now - (first as i64) * 35_000,
                None,
                Post {
                    attachments,
                    ..plain("")
                },
            ));
        }
    }
}

fn parse_selection(body: &[u8]) -> (bool, Vec<Uuid>) {
    let parsed: Value = serde_json::from_slice(body).unwrap_or_default();
    let all = parsed.get("all").and_then(Value::as_bool).unwrap_or(false);
    let ids = parsed
        .get("ids")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().and_then(|s| Uuid::parse_str(s).ok()))
                .collect()
        })
        .unwrap_or_default();
    (all, ids)
}

fn ok(value: Value) -> (u16, Vec<u8>) {
    (200, serde_json::to_vec(&value).unwrap())
}
