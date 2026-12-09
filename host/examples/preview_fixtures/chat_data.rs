use std::time::{SystemTime, UNIX_EPOCH};

use super::chat_thread_data::{
    PUBLIC_LAST_SEQ, THREAD_CONV_1_LAST, THREAD_CONV_2_LAST, THREAD_CONV_3_COUNT,
    build_rich_threads,
};
use super::chat_thread_lounge::{PUBLIC_UNREAD, SAVED_LAST_SEQ, SAVED_LAST_TEXT};
use sc_chat::sc_chat_wire::prost::Message as _;
use sc_chat::store::{StoredContent, StoredMessage};
use sc_chat::testkit::fixtures::{summary, text};
use sc_chat::testkit::{ME, PEER_DEVICE};
use sc_chat::{
    ConvId, ConversationKind, ConversationSummary, MemberRole, MemberState, MessageClass,
    MessagePreview, Millis, PreviewKind, UserRef,
};

use uuid::Uuid;

pub const PUBLIC_CONV_ID: u128 = 0x5000;
pub const BG_CONV_INDEX: usize = 12;
pub const TYPING_CONV_INDEX: usize = 4;

const NAMES: [&str; 24] = [
    "Mila Novak",
    "Kenji Sato",
    "Sora Takahashi",
    "Elena Rostova",
    "Devon Brooks",
    "Nadia Okafor",
    "Tomasz Kowalski",
    "Hana Lindqvist",
    "Mateo Silva",
    "Clara Moreau",
    "Riku Watanabe",
    "Zara Haddad",
    "Lukas Weber",
    "Amara Mensah",
    "Yuki Nakamura",
    "Freya Solberg",
    "Dante Moretti",
    "Ines Carvalho",
    "Soren Lind",
    "Leila Mansour",
    "Arjun Mehta",
    "Tessa Vance",
    "Kaelen Frost",
    "Nora Lindholm",
];

const GROUP_NAMES: [&str; 6] = [
    "Late Night Beatmakers",
    "Analog Synth Club",
    "Tape Loops & Breaks",
    "Ambient Collective",
    "Weekend Mix Exchange",
    "Modular Patch Notes",
];

const MESSAGES: [&str; 16] = [
    "Just bounced the new synth bass stem, check the low end when you have a minute.",
    "Are we still running the weekend mix swap at 9pm?",
    "Dropped a rough tape loop from last night's session.",
    "That snare tone sits right in the pocket now.",
    "Sending over the vocal chop pack after dinner.",
    "Clean transition at 2:14, love the filter sweep.",
    "Can you share the drum bus chain you used on this?",
    "Fresh coffee and modular patches all morning.",
    "Let's test the stereo width on headphones tonight.",
    "Uploaded the stems to the shared folder.",
    "The pad swells sound huge on studio monitors.",
    "Quick reminder to save the sub-bass preset.",
    "Listening to the ambient sketch on repeat right now.",
    "Just tweaked the reverb tail, feels much warmer.",
    "Great set yesterday, the crowd loved the closer.",
    "Ping me when the mastering pass is ready.",
];

const REQUEST_TEXTS: [&str; 5] = [
    "Hey! Loved your midnight synth set, would love to trade drum stems.",
    "Inviting you to our weekend vinyl listening group.",
    "Quick question about the tape saturation plugin you mentioned.",
    "Saw your ambient remix, want to collab on a short EP?",
    "Can I feature your track in our Friday night radio stream?",
];

pub fn now_ms() -> Millis {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(1_796_000_000_000)
}

pub fn conv_id(idx: usize) -> ConvId {
    ConvId::from_u128(0x1000 + idx as u128)
}

pub fn request_id(idx: usize) -> ConvId {
    ConvId::from_u128(0x3000 + idx as u128)
}

pub fn user_id(idx: usize) -> String {
    format!("{}", 500 + idx)
}

pub struct SeedBundle {
    pub convs: Vec<ConversationSummary>,
    pub users: Vec<UserRef>,
    pub messages: Vec<StoredMessage>,
}

fn preview(seq: i64, sender: &str, body: &str, ts: Millis) -> MessagePreview {
    MessagePreview {
        seq,
        sender: sender.to_owned(),
        kind: PreviewKind::Text,
        text: body.to_owned(),
        ts,
        expires_at: None,
    }
}

fn stored_text(conv: ConvId, seq: i64, sender: &str, body: &str, ts: Millis) -> StoredMessage {
    StoredMessage {
        conversation_id: conv,
        seq,
        client_id: Uuid::from_u128(conv.as_u128() ^ (seq as u128)),
        sender: sender.to_owned(),
        sender_device: Some(PEER_DEVICE),
        class: MessageClass::Post,
        epoch: 1,
        target_seq: None,
        ts,
        expires_at: None,
        local_only: false,
        content: StoredContent::Open(text(body).encode_to_vec()),
    }
}

pub fn build_seed(now: Millis) -> SeedBundle {
    let mut users = Vec::with_capacity(220);
    let mut convs = Vec::with_capacity(215);
    let mut messages = Vec::with_capacity(215);

    users.push(UserRef {
        id: ME.to_owned(),
        name: "Alex Mercer".to_owned(),
        avatar_url: None,
        permalink: Some("https://soundcloud.com/alex-mercer".to_owned()),
    });

    let pub_id = ConvId::from_u128(PUBLIC_CONV_ID);
    let pub_text = "Anyone spinning analog synths tonight?";
    let mut pub_conv = summary(pub_id, PUBLIC_LAST_SEQ);
    pub_conv.kind = ConversationKind::Public;
    pub_conv.role = MemberRole::Owner;
    pub_conv.title = Some("Community Lounge".to_owned());
    pub_conv.member_count = 148;
    pub_conv.slow_mode_s = 15;
    pub_conv.last_at = now - 45_000;
    pub_conv.last_read_seq = PUBLIC_LAST_SEQ - i64::from(PUBLIC_UNREAD);
    pub_conv.unread = PUBLIC_UNREAD;
    pub_conv.preview = Some(preview(
        PUBLIC_LAST_SEQ,
        &user_id(4),
        pub_text,
        now - 45_000,
    ));
    convs.push(pub_conv);

    let saved_id = conv_id(0);
    let mut saved = summary(saved_id, SAVED_LAST_SEQ);
    saved.kind = ConversationKind::Saved;
    saved.role = MemberRole::Owner;
    saved.member_count = 1;
    saved.last_at = now - 120_000;
    saved.last_read_seq = SAVED_LAST_SEQ;
    saved.pinned_at = Some(now - 900_000);
    saved.preview = Some(preview(SAVED_LAST_SEQ, ME, SAVED_LAST_TEXT, now - 120_000));
    convs.push(saved);

    for i in 1..=205usize {
        let base_name = NAMES[(i - 1) % NAMES.len()];
        let full_name = if i <= NAMES.len() {
            base_name.to_owned()
        } else {
            format!("{base_name} #{i}")
        };
        let uid = user_id(i);
        let uref = UserRef {
            id: uid.clone(),
            name: full_name,
            avatar_url: None,
            permalink: Some(format!("https://soundcloud.com/artist-{i}")),
        };
        users.push(uref.clone());

        let is_group = i == 2 || (i <= 36 && i % 9 == 0);
        let id = conv_id(i);
        let at = now - (i as i64) * 180_000;
        let msg = MESSAGES[i % MESSAGES.len()];
        let unread = match i {
            1 => 3,
            2 => 5,
            3 => 1,
            5 => 2,
            _ => 0,
        };
        let sender = if i % 4 == 0 && unread == 0 {
            ME.to_owned()
        } else {
            uid.clone()
        };
        let last_seq = match i {
            1 => THREAD_CONV_1_LAST,
            2 => THREAD_CONV_2_LAST,
            3 => THREAD_CONV_3_COUNT,
            _ => 10,
        };
        let mut c = summary(id, last_seq);
        c.kind = if is_group {
            ConversationKind::Group
        } else {
            ConversationKind::Direct
        };
        c.title = is_group.then(|| GROUP_NAMES[(i / 2) % GROUP_NAMES.len()].to_owned());
        c.peer = (!is_group).then_some(uref);
        c.role = if is_group && i == 2 {
            MemberRole::Owner
        } else {
            MemberRole::Member
        };
        c.member_count = if is_group { 6 + (i as u32 % 9) } else { 2 };
        c.last_at = at;
        c.last_read_seq = last_seq - i64::from(unread);
        c.unread = unread;
        c.mentions = if i == 1 || i == 2 { 1 } else { 0 };
        c.preview = Some(preview(last_seq, &sender, msg, at));
        c.muted_until = if i == 5 || i == 8 { Some(0) } else { None };
        c.pinned_at = match i {
            1 => Some(now - 600_000),
            2 => Some(now - 500_000),
            _ => None,
        };
        c.archived = (202..=205).contains(&i);
        c.ttl_s = if i == 1 {
            Some(86_400)
        } else if i == 6 {
            Some(3600)
        } else {
            None
        };
        c.history_locked = i == 7;
        c.has_draft = i == 4;
        convs.push(c);
        if i > 3 {
            messages.push(stored_text(id, 10, &sender, msg, at));
        }
    }

    for (r, body) in REQUEST_TEXTS.iter().enumerate() {
        let uid = format!("{}", 900 + r);
        let uref = UserRef {
            id: uid.clone(),
            name: format!("{} Guest", NAMES[(r + 10) % NAMES.len()]),
            avatar_url: None,
            permalink: None,
        };
        users.push(uref.clone());
        let is_group = r == 1;
        let id = request_id(r);
        let at = now - ((r + 1) as i64) * 300_000;
        let mut req = summary(id, 1);
        req.kind = if is_group {
            ConversationKind::Group
        } else {
            ConversationKind::Direct
        };
        req.title = is_group.then(|| "Weekend Vinyl Club".to_owned());
        req.peer = (!is_group).then_some(uref);
        req.state = MemberState::Invited;
        req.accepted = false;
        req.member_count = if is_group { 5 } else { 2 };
        req.last_at = at;
        req.unread = 1;
        req.preview = Some(preview(1, &uid, body, at));
        convs.push(req);
        messages.push(stored_text(id, 1, &uid, body, at));
    }

    messages.extend(build_rich_threads(now));
    super::chat_room_data::seed_room_chat(now, &mut convs, &mut users, &mut messages);

    SeedBundle {
        convs,
        users,
        messages,
    }
}
