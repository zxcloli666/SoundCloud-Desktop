use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use sc_chat::ConvId;
use sc_chat::channel::OckPin;
use sc_chat::crypto::Ck;
use sc_chat::sc_chat_wire::ock::OckSecret;
use sc_chat::sc_chat_wire::prost::Message as _;
use sc_chat::sc_chat_wire::proto::Inner;
use sc_chat::sc_chat_wire::random_bytes;
use sc_chat::sc_chat_wire::seal::open_request;
use sc_chat::store::SyncState;
use sc_chat::testkit::fixtures::{answer, card, keys, view};
use sc_chat_app::Chat;
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Notify, watch};

use super::chat_data::{BG_CONV_INDEX, TYPING_CONV_INDEX, build_seed, conv_id, now_ms, user_id};
use super::chat_media::MediaBucket;
use super::chat_origin_routes::handle_thread_route;
use super::chat_payloads::{
    CK, INC, config_json, current_device_json, default_settings_json, devices_json, err_json,
    ok_json, read_http_body, sealed_post, waiting_device_json, write_http, write_sealed,
};
use super::chat_storage::{StorageFixture, seed_storage_key_messages};

pub struct ChatOrigin {
    pub base: String,
    state: Arc<OriginState>,
}

struct OriginState {
    secret: OckSecret,
    mode: String,
    seeded: AtomicBool,
    chat: OnceLock<Chat>,
    bound: Notify,
    pos: AtomicU64,
    bg_seq: AtomicI64,
    sync_tx: watch::Sender<Option<Value>>,
    settings: Mutex<Value>,
    bucket: MediaBucket,
    storage: StorageFixture,
}

impl ChatOrigin {
    pub async fn start(mode: String) -> Self {
        let seed = random_bytes::<32>().unwrap();
        let secret = OckSecret::from_bytes(&seed).unwrap();
        let mut init = answer(1, INC, Vec::new());
        init["requests_count"] = json!(5);
        let (sync_tx, _) = watch::channel(Some(init));
        let bucket = MediaBucket::start().await;
        let storage = StorageFixture::new(now_ms());
        let state = Arc::new(OriginState {
            secret,
            mode,
            seeded: AtomicBool::new(false),
            chat: OnceLock::new(),
            bound: Notify::new(),
            pos: AtomicU64::new(1),
            bg_seq: AtomicI64::new(1100),
            sync_tx,
            settings: Mutex::new(default_settings_json(now_ms())),
            bucket,
            storage,
        });
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let serving = state.clone();
        tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                let s = serving.clone();
                tokio::spawn(async move {
                    serve_conn(socket, s).await;
                });
            }
        });
        Self { base, state }
    }

    pub fn pin(&self) -> OckPin {
        (1, self.state.secret.public())
    }

    pub fn bind_chat(&self, chat: Chat) {
        let _ = self.state.chat.set(chat);
        self.state.bound.notify_waiters();
    }

    pub fn push_bg_message(&self, conv_idx: Option<usize>, text_body: &str) -> (ConvId, i64) {
        let idx = conv_idx.unwrap_or(BG_CONV_INDEX);
        let (id, sender) = (conv_id(idx), user_id(idx));
        let seq = self.state.bg_seq.fetch_add(1, Ordering::SeqCst) + 1;
        let msg = sealed_post(id, seq, &sender, text_body, now_ms());
        self.state.emit_conv(id, seq, None, vec![msg], Vec::new());
        (id, seq)
    }

    pub fn push_typing(&self) -> ConvId {
        let (id, sender) = (conv_id(TYPING_CONV_INDEX), user_id(TYPING_CONV_INDEX));
        self.state.emit_conv(id, 10, None, Vec::new(), vec![sender]);
        id
    }

    pub fn push_device_alert(&self) {
        self.state
            .emit_sync(Vec::new(), Some(json!([waiting_device_json(now_ms())])));
    }

    pub fn push_room_system(&self, sender: &str, body_json: Value) {
        let id = ConvId::from_u128(super::chat_room_data::ROOM_CONV_ID);
        let seq = self.state.bg_seq.fetch_add(1, Ordering::SeqCst) + 1;
        let msg = super::chat_room_data::system_wire_message(seq, sender, body_json);
        self.state.emit_conv(id, seq, None, vec![msg], Vec::new());
    }

    pub fn set_upload_hold(&self, on: bool) {
        self.state.bucket.set_hold(on);
    }
    pub fn set_upload_slow_ms(&self, ms: u64) {
        self.state.bucket.set_slow_ms(ms);
    }
    pub fn uploaded_count(&self) -> usize {
        self.state.bucket.uploaded_count()
    }
}

async fn serve_conn(mut socket: TcpStream, state: Arc<OriginState>) {
    let Some(body) = read_http_body(&mut socket).await else {
        return;
    };
    let Ok(opened) = open_request(&body, &state.secret) else {
        write_http(&mut socket, 400, &[]).await;
        return;
    };
    let inner = Inner::decode(opened.inner.as_slice()).unwrap();
    let (status, payload) = state.handle(inner).await;
    write_sealed(&mut socket, &opened, status, payload).await;
}

impl OriginState {
    fn emit_conv(
        &self,
        id: ConvId,
        seq: i64,
        rev: Option<i64>,
        msgs: Vec<Value>,
        typing: Vec<String>,
    ) {
        let mut entry = json!({
            "id": id, "last_seq": seq, "key_epoch": 1,
            "messages": msgs, "more": false, "marks": [], "typing": typing,
        });
        if let Some(r) = rev {
            entry["rev"] = json!(r);
        }
        self.emit_sync(vec![entry], None);
    }

    fn emit_sync(&self, convs: Vec<Value>, devices: Option<Value>) {
        let pos = self.pos.fetch_add(1, Ordering::SeqCst) + 1;
        let mut payload = answer(pos, INC, convs);
        payload["requests_count"] = json!(5);
        if let Some(d) = devices {
            payload["devices"] = d;
        }
        self.sync_tx.send_replace(Some(payload));
        if let Some(chat) = self.chat.get() {
            chat.runtime().kick();
        }
    }

    fn ensure_seeded(&self) {
        if self.seeded.swap(true, Ordering::SeqCst) {
            return;
        }
        let Some(chat) = self.chat.get() else {
            return;
        };
        let Some(core) = chat.runtime().core() else {
            self.seeded.store(false, Ordering::SeqCst);
            return;
        };
        let mut bundle = build_seed(now_ms());
        seed_storage_key_messages(now_ms(), &mut bundle.messages);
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
    }

    async fn handle(&self, inner: Inner) -> (u16, Vec<u8>) {
        let now = now_ms();
        match (inner.method.as_str(), inner.path.as_str()) {
            ("GET", "/chat/config") => ok_json(config_json(now)),
            ("POST", "/chat/devices") => match self.mode.as_str() {
                "relogin" => err_json(401, "chat_relogin_required"),
                "limit" => err_json(409, "chat_device_cap"),
                _ => {
                    if self.chat.get().is_none() {
                        let _ = tokio::time::timeout(Duration::from_secs(3), self.bound.notified())
                            .await;
                    }
                    self.ensure_seeded();
                    ok_json(current_device_json(now))
                }
            },
            ("PUT", "/chat/devices/me") => ok_json(current_device_json(now)),
            ("GET", "/chat/devices") => ok_json(devices_json(now)),
            ("GET", "/chat/settings") => ok_json(self.settings.lock().unwrap().clone()),
            ("PUT", "/chat/settings") => {
                let mut cur = self.settings.lock().unwrap();
                if let Ok(patch) = serde_json::from_slice::<Value>(&inner.body) {
                    for key in ["dm_policy", "read_receipts", "typing", "presence_share"] {
                        if let Some(val) = patch.get(key) {
                            cur[key] = val.clone();
                        }
                    }
                }
                ok_json(cur.clone())
            }
            ("POST", "/chat/sync") => self.handle_sync(&inner.body).await,
            ("GET", "/chat/conversations") => ok_json(json!([])),
            ("POST", "/chat/conversations") => ok_json(view(ConvId::new_v4(), 0)),
            ("GET", "/chat/users") => ok_json(json!([card("501", "Mila Novak")])),
            ("GET", p) if p.starts_with("/chat/conversations/") && p.ends_with("/keys") => {
                let raw = p
                    .trim_start_matches("/chat/conversations/")
                    .trim_end_matches("/keys");
                ok_json(keys(
                    ConvId::parse_str(raw).unwrap_or_else(|_| conv_id(1)),
                    &[1],
                ))
            }
            ("DELETE", p) if p.starts_with("/chat/blocks/") => {
                let uid = p.trim_start_matches("/chat/blocks/");
                if let Some(arr) = self.settings.lock().unwrap()["blocked"].as_array_mut() {
                    arr.retain(|b| b["user_id"].as_str() != Some(uid));
                }
                (204, Vec::new())
            }
            ("PUT", p) if p.starts_with("/chat/blocks/") => (204, Vec::new()),
            ("POST", p)
                if p.starts_with("/chat/conversations/")
                    && (p.ends_with("/decline") || p.ends_with("/accept")) =>
            {
                (204, Vec::new())
            }
            (m, p) => {
                if let Some((st, bytes, rev)) =
                    super::chat_room_data::handle_backdrop_and_room_route(m, p, &inner.body)
                {
                    if let Some((cid, r)) = rev {
                        self.emit_conv(cid, 10, Some(r), Vec::new(), Vec::new());
                    }
                    return (st, bytes);
                }
                self.storage
                    .handle_route(m, p, &inner.body, &self.bucket)
                    .or_else(|| {
                        let seq = self.bg_seq.fetch_add(1, Ordering::SeqCst) + 1;
                        handle_thread_route(m, p, &inner.body, seq)
                    })
                    .unwrap_or_else(|| ok_json(json!({ "ok": true })))
            }
        }
    }

    async fn handle_sync(&self, body: &[u8]) -> (u16, Vec<u8>) {
        self.ensure_seeded();
        let asked: Value = serde_json::from_slice(body).unwrap_or_default();
        let asked_pos = asked["pos"].as_u64().unwrap_or(0);
        let mut rx = self.sync_tx.subscribe();
        loop {
            if let Some(payload) = rx.borrow().clone()
                && payload["pos"].as_u64().unwrap_or(0) > asked_pos
            {
                return ok_json(payload);
            }
            if rx.changed().await.is_err() {
                return ok_json(answer(asked_pos, INC, Vec::new()));
            }
        }
    }
}
