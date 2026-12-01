pub mod feed;
pub mod http;
pub mod origin;

use std::sync::Arc;

use sc_chat::crypto::Ck;
use sc_chat::store::SyncState;
use sc_chat::testkit::fixtures::{answer, device, summary};
use sc_chat::testkit::{DEVICE, ME, START_MS, Server, Step, TestClock};
use sc_chat::{ConvId, ConversationSummary, Tier, UserRef};
use sc_chat_app::Chat;
use serde_json::{Value, json};
use uuid::Uuid;

use feed::CK;
use origin::Origin;

pub const INC: Uuid = Uuid::from_u128(0x1c);
pub const TOKEN: &str = "chat-session-token";

pub struct Stack {
    pub server: Arc<Server>,
    pub origin: Origin,
}

impl Stack {
    pub async fn start() -> Self {
        let server = Arc::new(Server::new(
            &[Tier::Direct],
            Arc::new(TestClock::at(START_MS)),
        ));
        let origin = Origin::start(server.clone()).await;
        Self { server, origin }
    }

    pub fn script(&self, chat: &Chat, convs: Vec<ConversationSummary>, users: Vec<UserRef>) {
        let runtime = chat.runtime().clone();
        let hook = move || {
            let core = runtime.core().expect("the chat core is open");
            core.store
                .set_sync_state(SyncState {
                    pos: 0,
                    inc: Some(INC),
                })
                .unwrap();
            core.store.put_users(&users).unwrap();
            core.store.put_conversations(&convs).unwrap();
            for conv in &convs {
                core.store.put_ck(conv.id, 1, &Ck::from_bytes(CK)).unwrap();
            }
            core.sync.load_tally().unwrap();
        };
        self.server.json("GET", "/chat/config", config());
        self.server.on(
            "POST",
            "/chat/devices",
            Step::Run(Box::new(hook), Box::new(Step::Json(200, device_view()))),
        );
        self.server.json("PUT", "/chat/devices/me", device_view());
        self.origin.feed.offer(answer(1, INC, Vec::new()));
    }
}

pub fn conv(n: u128) -> ConversationSummary {
    summary(ConvId::from_u128(n), 2)
}

pub fn user(id: &str, name: &str) -> UserRef {
    UserRef {
        id: id.to_owned(),
        name: name.to_owned(),
        avatar_url: None,
        permalink: None,
    }
}

fn device_view() -> Value {
    device(DEVICE, START_MS, true, true)
}

fn config() -> Value {
    json!({
        "enabled": true,
        "access": "all",
        "send_paused": false,
        "hold_max_ms": 20_000,
        "server_now": START_MS,
        "incarnation": "00000000-0000-0000-0000-000000000000",
        "ock_current": 1,
        "limits": {
            "text_max": 4096,
            "embeds_max": 3,
            "group_members_max": 200,
            "devices_max": 10,
            "envelope_max": 65_536,
            "disappearing_ttls": [3_600],
        },
        "user_id": ME,
        "media": {
            "uploads": true,
            "star": true,
            "quota": 1_073_741_824,
            "used": 1_024,
            "limits": {"album_max": 10, "room_album_max": 4},
        },
    })
}
