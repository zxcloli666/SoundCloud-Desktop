use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{LazyLock, Mutex, PoisonError};

use sc_chat::api::wire::b64;
use sc_chat::store::{StoredContent, StoredMessage};
use sc_chat::testkit::ME;
use sc_chat::testkit::fixtures::{summary, view};
use sc_chat::{
    ConvId, ConversationBackdrop, ConversationKind, ConversationSummary, Embed, EmbedKind,
    MemberRole, MessageClass, Millis, RoomBackdrop, SystemEvent, SystemKind, UserRef,
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::chat_data::{PUBLIC_CONV_ID, conv_id, now_ms};
use super::chat_thread_data::{PUBLIC_LAST_SEQ, make_post, msg_id, plain};
use super::together::{apply_room_settings, push_room_suggest_event};
use super::together_data::cover;

pub const ROOM_CONV_ID: u128 = 0x6000;
const ROOM_LAST_SEQ: i64 = 7;

fn preset_bg(id: &str, by: &str) -> ConversationBackdrop {
    ConversationBackdrop {
        look: RoomBackdrop::Preset { id: id.to_owned() },
        by: by.to_owned(),
    }
}

static BACKDROPS: LazyLock<Mutex<HashMap<ConvId, Option<ConversationBackdrop>>>> =
    LazyLock::new(|| {
        let mut map = HashMap::new();
        map.insert(conv_id(1), Some(preset_bg("aurora", ME)));
        map.insert(
            ConvId::from_u128(ROOM_CONV_ID),
            Some(preset_bg("aurora", "7")),
        );
        Mutex::new(map)
    });

static REV_SEQ: AtomicI64 = AtomicI64::new(10);

fn next_rev() -> i64 {
    REV_SEQ.fetch_add(1, Ordering::SeqCst) + 1
}

fn track_embed(id: u64, title: &str, artist: &str, slug: &str, duration_ms: u64) -> Embed {
    Embed {
        kind: EmbedKind::Track,
        urn: format!("soundcloud:tracks:{id}"),
        permalink: format!("https://soundcloud.com/{slug}"),
        secret_token: None,
        title: title.to_owned(),
        artist: Some(artist.to_owned()),
        artwork_url: Some(cover(slug)),
        duration_ms: Some(duration_ms),
        access: None,
        at_ms: None,
        room: None,
        tracks: Vec::new(),
    }
}

fn sys_msg(conv: ConvId, seq: i64, sender: &str, ts: Millis, ev: SystemEvent) -> StoredMessage {
    StoredMessage {
        conversation_id: conv,
        seq,
        client_id: msg_id(conv, seq),
        sender: sender.to_owned(),
        sender_device: None,
        class: MessageClass::System,
        epoch: 0,
        target_seq: None,
        ts,
        expires_at: None,
        local_only: false,
        content: StoredContent::System(ev),
    }
}

fn empty_sys(kind: SystemKind) -> SystemEvent {
    SystemEvent {
        kind,
        actor: None,
        target: None,
        name: None,
        ttl_s: None,
        until: None,
        track: None,
        role: None,
        on: None,
    }
}

pub fn seed_room_chat(
    now: Millis,
    convs: &mut Vec<ConversationSummary>,
    users: &mut Vec<UserRef>,
    messages: &mut Vec<StoredMessage>,
) {
    if let Some(first) = convs.iter_mut().find(|c| c.id == conv_id(1)) {
        first.backdrop = Some(preset_bg("aurora", ME));
    }
    for (id, name, slug) in [
        ("7", "loli", "nightcall"),
        ("41", "Mika", "acid-rain"),
        ("42", "Sora", "resonance"),
        ("43", "Kira", "archangel"),
    ] {
        users.push(UserRef {
            id: id.to_owned(),
            name: name.to_owned(),
            avatar_url: Some(cover(slug)),
            permalink: None,
        });
    }

    let rid = ConvId::from_u128(ROOM_CONV_ID);
    let mut rc = summary(rid, ROOM_LAST_SEQ);
    rc.kind = ConversationKind::Room;
    rc.role = MemberRole::Owner;
    rc.title = Some("Midnight Synth Session".to_owned());
    rc.room_code = Some("N7K4MX".to_owned());
    rc.member_count = 4;
    rc.last_at = now - 15_000;
    rc.last_read_seq = ROOM_LAST_SEQ;
    rc.backdrop = Some(preset_bg("aurora", "7"));
    convs.push(rc);

    let nightcall = track_embed(
        101,
        "Kavinsky - Nightcall",
        "Kavinsky",
        "nightcall",
        258_000,
    );
    let resonance = track_embed(104, "HOME - Resonance", "HOME", "resonance", 212_000);

    let mut ev_track = empty_sys(SystemKind::Track);
    ev_track.actor = Some("7".to_owned());
    ev_track.track = Some(Box::new(nightcall));

    let mut ev_mod = empty_sys(SystemKind::Moderator);
    ev_mod.actor = Some("7".to_owned());
    ev_mod.target = Some("41".to_owned());
    ev_mod.name = Some("Mika".to_owned());
    ev_mod.on = Some(true);

    let mut ev_sug = empty_sys(SystemKind::Suggest);
    ev_sug.actor = Some("41".to_owned());
    ev_sug.name = Some("Mika".to_owned());
    ev_sug.track = Some(Box::new(resonance));

    messages.push(sys_msg(rid, 1, "7", now - 180_000, ev_track));
    messages.push(make_post(
        rid,
        2,
        "41",
        now - 150_000,
        None,
        plain("That analog bassline hits so clean on late night speakers."),
    ));
    messages.push(sys_msg(rid, 3, "7", now - 120_000, ev_mod));
    messages.push(make_post(
        rid,
        4,
        "42",
        now - 90_000,
        None,
        plain("Aurora backdrop fits this set perfectly."),
    ));
    messages.push(sys_msg(rid, 5, "41", now - 60_000, ev_sug));
    messages.push(make_post(
        rid,
        6,
        ME,
        now - 35_000,
        None,
        plain("Adding Resonance up next right after this one."),
    ));
    messages.push(make_post(
        rid,
        7,
        "43",
        now - 15_000,
        None,
        plain("Volume is locked in, ready for the transition!"),
    ));
}

pub fn system_wire_message(seq: i64, sender: &str, body_json: Value) -> Value {
    let bytes = serde_json::to_vec(&body_json).unwrap();
    json!({
        "seq": seq,
        "client_id": Uuid::from_u128(0xA000 + seq as u128),
        "sender": sender,
        "sender_device": null,
        "class": "system",
        "epoch": 0,
        "target_seq": null,
        "body": b64::encode(&bytes),
        "ts": now_ms(),
        "expires_at": null,
    })
}

pub fn conv_view_with_backdrop(id: ConvId) -> Value {
    let mut v = view(id, PUBLIC_LAST_SEQ);
    if id == ConvId::from_u128(PUBLIC_CONV_ID) {
        v["kind"] = json!("public");
        v["peer"] = Value::Null;
        v["me"]["role"] = json!("owner");
        v["settings"] = json!({ "slow_mode_s": 15 });
    } else if id == ConvId::from_u128(ROOM_CONV_ID) {
        v["kind"] = json!("room");
        v["peer"] = Value::Null;
        v["room_ref"] = json!("N7K4MX");
        v["me"]["role"] = json!("owner");
    }
    super::chat_saved::dress_saved(id, &mut v);
    if let Some(bg) = BACKDROPS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&id)
        .cloned()
    {
        v["backdrop"] = bg
            .map(|b| serde_json::to_value(b).unwrap())
            .unwrap_or(Value::Null);
    }
    v
}

pub type RoomRouteReply = (u16, Vec<u8>, Option<(ConvId, i64)>);

pub fn handle_backdrop_and_room_route(
    method: &str,
    path: &str,
    body: &[u8],
) -> Option<RoomRouteReply> {
    match (method, path) {
        ("PUT", p) if p.starts_with("/chat/conversations/") && p.ends_with("/backdrop") => {
            let raw = p
                .trim_start_matches("/chat/conversations/")
                .trim_end_matches("/backdrop");
            let id = ConvId::parse_str(raw).unwrap_or_else(|_| conv_id(1));
            let parsed: Option<RoomBackdrop> = serde_json::from_slice(body).ok().flatten();
            let entry = parsed.map(|look| ConversationBackdrop {
                look,
                by: ME.to_owned(),
            });
            BACKDROPS
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(id, entry);
            let v = conv_view_with_backdrop(id);
            Some((200, serde_json::to_vec(&v).unwrap(), Some((id, next_rev()))))
        }
        ("POST", p) if p.starts_with("/chat/conversations/") && p.ends_with("/backdrop/report") => {
            Some((204, Vec::new(), None))
        }
        ("GET", p) if p.starts_with("/chat/rooms/") && p.ends_with("/chat") => {
            let payload = json!({
                "conversation_id": ConvId::from_u128(ROOM_CONV_ID),
                "from_seq": 0
            });
            Some((200, serde_json::to_vec(&payload).unwrap(), None))
        }
        ("PUT", p) if p.starts_with("/chat/rooms/") && p.ends_with("/settings") => {
            let patch: Value = serde_json::from_slice(body).unwrap_or_default();
            apply_room_settings(&patch);
            Some((200, b"{}".to_vec(), None))
        }
        ("POST", p) if p.starts_with("/chat/rooms/") && p.ends_with("/suggest") => {
            let payload: Value = serde_json::from_slice(body).unwrap_or_default();
            push_room_suggest_event(&payload["track"]);
            Some((204, Vec::new(), None))
        }
        ("PUT", p)
            if p.starts_with("/chat/rooms/")
                && (p.contains("/moderators/") || p.ends_with("/mute")) =>
        {
            Some((204, Vec::new(), None))
        }
        ("DELETE", p) if p.starts_with("/chat/rooms/") && p.contains("/members/") => {
            Some((204, Vec::new(), None))
        }
        _ => None,
    }
}
