mod common;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use common::{FAKE_TOKEN, USER, eventually, slice, subscribe};
use sc_api::testing::{Gate, Hit, Reply, Server, endpoints};
use sc_auth::Auth;
use sc_rooms::{CHAT_KEY, OPEN_KEY, STATE_KEY, SYNC_KEY};
use scd_discord::{Activity, DiscordConfig, DriverError, Party, PresenceDriver};
use serde_json::{Value, json};

const HOST_CODE: &str = "H7K2MX";
const INVITE_CODE: &str = "K7M2QX";
const CREATED_AT: i64 = 1_700_000_000_000;

#[derive(Clone, Default)]
struct Parties(Arc<Mutex<Vec<Option<Party>>>>);

impl Parties {
    fn last(&self) -> Option<Option<Party>> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .last()
            .cloned()
    }
}

struct Recording(Parties);

impl PresenceDriver for Recording {
    fn connect(&mut self) -> Result<(), DriverError> {
        Ok(())
    }

    fn set(&mut self, activity: &Activity) -> Result<(), DriverError> {
        self.0
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(activity.party.clone());
        Ok(())
    }

    fn clear(&mut self) -> Result<(), DriverError> {
        Ok(())
    }

    fn close(&mut self) {}
}

struct RoomApiState {
    public: bool,
    version: u64,
    left: Vec<String>,
}

fn room_view(
    code: &str,
    host_id: &str,
    members: Value,
    online: Value,
    public: bool,
    version: u64,
) -> String {
    json!({
        "code": code,
        "hostId": host_id,
        "version": version,
        "createdAt": CREATED_AT,
        "members": members,
        "playback": { "status": "idle", "positionMs": 0, "at": CREATED_AT, "rate": 1.0, "crossfadeSec": 0 },
        "public": public,
        "title": "Night Mix",
        "chatEnabled": true,
        "moderators": [],
        "muted": [],
        "slowModeS": 0,
        "links": true,
        "perks": { "starHost": false, "capacity": 10, "modsMax": 3 },
        "online": online,
        "serverNow": CREATED_AT + 100
    })
    .to_string()
}

fn host_view(public: bool, version: u64) -> String {
    room_view(
        HOST_CODE,
        "7",
        json!([{ "userId": "7", "name": "fixture", "joinedAt": CREATED_AT }]),
        json!(["7"]),
        public,
        version,
    )
}

fn guest_view(code: &str) -> String {
    room_view(
        code,
        "99",
        json!([
            { "userId": "99", "name": "dj", "joinedAt": CREATED_AT },
            { "userId": "7", "name": "fixture", "joinedAt": CREATED_AT + 50 }
        ]),
        json!(["99", "7"]),
        false,
        2,
    )
}

async fn rooms_server() -> (Server, Arc<Mutex<RoomApiState>>, Gate) {
    let state = Arc::new(Mutex::new(RoomApiState {
        public: false,
        version: 1,
        left: Vec::new(),
    }));
    let gate = Gate::closed();
    let shared = Arc::clone(&state);
    let poll_gate = gate.clone();
    let server = Server::start(move |hit: &Hit| {
        let path = hit.path.split('?').next().unwrap_or("");
        let poll = hit.path.contains("since=");
        let gated = |body: String| {
            let reply = Reply::json(200, &body);
            if poll { reply.until(&poll_gate) } else { reply }
        };
        match (hit.method.as_str(), path) {
            ("GET", "/me") => Reply::json(200, USER),
            ("GET", "/me/subscription") => Reply::json(200, r#"{"premium":false}"#),
            ("GET", "/rooms/public") => Reply::json(
                200,
                &json!({
                    "collection": [{
                        "hostId": "99", "title": "Open Floor", "hostName": "dj",
                        "status": "playing", "listeners": 2, "capacity": 10,
                        "full": false, "starHost": false, "createdAt": CREATED_AT
                    }]
                })
                .to_string(),
            ),
            ("POST", "/rooms") => {
                let mut guard = shared.lock().unwrap();
                guard.public = false;
                guard.version = 1;
                Reply::json(200, &host_view(guard.public, guard.version))
            }
            ("PUT", p) if p == format!("/rooms/{HOST_CODE}/visibility") => {
                let body: Value = serde_json::from_str(&hit.body).unwrap_or_default();
                let mut guard = shared.lock().unwrap();
                guard.public = body["public"].as_bool().unwrap_or(false);
                guard.version += 1;
                Reply::json(200, &host_view(guard.public, guard.version))
            }
            ("POST", p) if p == format!("/rooms/{INVITE_CODE}/members") => {
                Reply::json(200, &guest_view(INVITE_CODE))
            }
            ("GET", p) if p == format!("/rooms/{HOST_CODE}") => {
                let guard = shared.lock().unwrap();
                gated(host_view(guard.public, guard.version))
            }
            ("GET", p) if p == format!("/rooms/{INVITE_CODE}") => gated(guest_view(INVITE_CODE)),
            ("DELETE", p) if p.starts_with("/rooms/") && p.ends_with("/members/me") => {
                let code = p
                    .trim_start_matches("/rooms/")
                    .trim_end_matches("/members/me");
                shared.lock().unwrap().left.push(code.to_owned());
                Reply::json(200, "{}")
            }
            ("GET", p) if p.starts_with("/tracks/") && p.ends_with("/stream") => {
                Reply::json(307, "").header("location", "/audio/1")
            }
            ("GET", "/audio/1") => Reply::json(200, &silent_wav()).header("x-audio-quality", "hq"),
            _ => Reply::json(200, "{}"),
        }
    })
    .await;
    (server, state, gate)
}

fn silent_wav() -> String {
    let samples: u32 = 8_000;
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((36 + samples).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(8u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(samples.to_le_bytes());
    bytes.resize(bytes.len() + samples as usize, b'@');
    String::from_utf8(bytes).unwrap()
}

fn track() -> Value {
    json!({
        "id": 1, "urn": "soundcloud:tracks:1", "title": "Room Track", "duration": 60_000,
        "permalink_url": "https://soundcloud.com/fixture/room-track",
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" }
    })
}

fn store_slice(host: &scd_host::Host, key: &str) -> Value {
    (*host.app().store().get(key).unwrap().value).clone()
}

fn point_api(setup: &mut scd_host::Setup, base: String) {
    let status = setup.api.status.clone();
    setup.api = endpoints(&base, &base, &status);
    setup.bases.api = base.clone();
    setup.bases.api_star = base.clone();
    setup.bases.stream = base.clone();
    setup.bases.stream_star = base.clone();
    setup.bases.storage = base.clone();
    setup.bases.storage_star = base;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn rooms_slices_rpc_invite_link_discord_party_and_sign_out_through_the_host() {
    let (server, api_state, _gate) = rooms_server().await;
    let parties = Parties::default();
    let driver = Recording(parties.clone());
    let base = server.base.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            point_api(setup, base);
            setup.discord = DiscordConfig::custom(Box::new(driver));
        },
    )
    .await;

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[STATE_KEY, SYNC_KEY, OPEN_KEY, CHAT_KEY]).await;
    assert_eq!(slice(&snapshot, STATE_KEY)["phase"], "idle");
    assert_eq!(slice(&snapshot, SYNC_KEY)["phase"], "idle");
    assert_eq!(slice(&snapshot, OPEN_KEY)["loaded"], false);
    assert_eq!(slice(&snapshot, CHAT_KEY)["link"], "idle");

    let app = fixture.host.app();
    app.state::<Auth>().set_session(FAKE_TOKEN).await.unwrap();

    let open = app.dispatch("rooms.open_list", json!(null)).await.unwrap();
    assert_eq!(open["loaded"], true);
    assert_eq!(open["rooms"][0]["hostId"], "99");

    let created = app
        .dispatch(
            "rooms.create",
            json!({ "public": false, "title": "  Night   Mix  " }),
        )
        .await
        .unwrap();
    assert_eq!(created["phase"], "live");
    assert_eq!(created["role"], "host");
    assert_eq!(created["code"], HOST_CODE);

    let share = app.dispatch("rooms.share_text", json!(null)).await.unwrap();
    assert!(share.as_str().unwrap().contains(HOST_CODE));

    let toggled = app
        .dispatch("rooms.set_public", json!({ "public": true }))
        .await
        .unwrap();
    assert_eq!(toggled["public"], true);
    assert!(app.dispatch("rooms.sync_stats", json!(null)).await.unwrap()["nudging"].is_boolean());

    fixture
        .rpc(&cookie, "player.play", json!({ "track": track() }))
        .await;
    eventually("discord party set from room", || async {
        parties.last()
            == Some(Some(Party {
                id: format!("together-7-{CREATED_AT}"),
                size: 1,
                max: 10,
            }))
    })
    .await;

    app.dispatch("rooms.leave", json!(null)).await.unwrap();
    assert_eq!(store_slice(&fixture.host, STATE_KEY)["phase"], "idle");
    assert!(
        api_state
            .lock()
            .unwrap()
            .left
            .contains(&HOST_CODE.to_owned())
    );
    eventually("discord party cleared after leave", || async {
        parties.last() == Some(None)
    })
    .await;

    app.dispatch(
        "link.incoming",
        json!({ "text": "scd://invite?token=abcdefghijklmnopqrstuv" }),
    )
    .await
    .unwrap();
    tokio::time::sleep(Duration::from_millis(80)).await;
    assert_eq!(store_slice(&fixture.host, STATE_KEY)["phase"], "idle");

    app.dispatch(
        "link.incoming",
        json!({ "text": format!("scd://invite?token={INVITE_CODE}") }),
    )
    .await
    .unwrap();
    eventually("invite link joined room", || async {
        let state = store_slice(&fixture.host, STATE_KEY);
        state["phase"] == "live" && state["code"] == INVITE_CODE && state["role"] == "guest"
    })
    .await;

    app.dispatch("auth.logout", json!(null)).await.unwrap();
    eventually("sign-out clears rooms slices", || async {
        let state = store_slice(&fixture.host, STATE_KEY);
        let sync = store_slice(&fixture.host, SYNC_KEY);
        let open = store_slice(&fixture.host, OPEN_KEY);
        let chat = store_slice(&fixture.host, CHAT_KEY);
        state["phase"] == "idle"
            && state["code"].is_null()
            && sync["phase"] == "idle"
            && sync["onlineCount"] == 0
            && open["loaded"] == false
            && open["rooms"].as_array().unwrap().is_empty()
            && chat["link"] == "idle"
    })
    .await;
}
