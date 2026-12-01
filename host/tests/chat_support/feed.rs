use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use sc_chat::api::wire::b64;
use sc_chat::crypto::{Ck, MessageAt, seal_message};
use sc_chat::testkit::fixtures::text;
use sc_chat::testkit::{PEER_DEVICE, START_MS};
use sc_chat::{ConvId, MessageClass};
use serde_json::{Value, json};
use tokio::sync::watch;
use uuid::Uuid;

pub const CK: [u8; 32] = [7; 32];
const SYNC: &str = "/chat/sync";

#[derive(Default)]
pub struct Feed {
    on: AtomicBool,
    top: AtomicU64,
    next: watch::Sender<Option<Value>>,
    asked: Mutex<Vec<Value>>,
}

pub fn client(seq: i64) -> Uuid {
    Uuid::from_u128(0x1000 + seq as u128)
}

pub fn post_from(conv: ConvId, seq: i64, sender: &str, body: &str) -> Value {
    let at = MessageAt {
        conversation_id: conv,
        epoch: 1,
        sender_device: PEER_DEVICE,
        client_id: client(seq),
        class: MessageClass::Post,
    };
    let sealed = seal_message(&Ck::from_bytes(CK), &at, &text(body)).unwrap();
    json!({
        "seq": seq,
        "client_id": client(seq),
        "sender": sender,
        "sender_device": PEER_DEVICE,
        "class": "post",
        "epoch": 1,
        "target_seq": null,
        "body": b64::encode(&sealed),
        "ts": START_MS + seq * 1000,
        "expires_at": null,
    })
}

pub fn entry_of(conv: ConvId, last_seq: i64, messages: Vec<Value>) -> Value {
    json!({
        "id": conv,
        "last_seq": last_seq,
        "key_epoch": 1,
        "messages": messages,
        "more": false,
        "marks": [],
        "typing": [],
    })
}

impl Feed {
    pub fn takes(&self, method: &str, path: &str) -> bool {
        self.on.load(Ordering::SeqCst) && method == "POST" && path == SYNC
    }

    pub async fn answer(&self, body: &[u8]) -> Vec<u8> {
        let asked: Value = serde_json::from_slice(body).unwrap();
        let pos = asked["pos"].clone();
        self.asked.lock().unwrap().push(asked);
        self.next.send_if_modified(|next| {
            let applied = next.as_ref().is_some_and(|answer| answer["pos"] == pos);
            if applied {
                *next = None;
            }
            applied
        });
        let offered = self.next.borrow().clone();
        if let Some(answer) = offered {
            return serde_json::to_vec(&answer).unwrap();
        }
        std::future::pending().await
    }

    pub fn offer(&self, answer: Value) {
        let pos = answer["pos"].as_u64().unwrap();
        let top = self.top.fetch_max(pos, Ordering::SeqCst);
        assert!(top < pos, "pos moves forward: {top} then {pos}");
        self.on.store(true, Ordering::SeqCst);
        self.next.send_replace(Some(answer));
    }

    pub async fn applied(&self, what: &str) {
        let mut next = self.next.subscribe();
        tokio::time::timeout(Duration::from_secs(10), next.wait_for(Option::is_none))
            .await
            .unwrap_or_else(|_| panic!("{what}: the client still asks with the old pos"))
            .unwrap();
    }
}
