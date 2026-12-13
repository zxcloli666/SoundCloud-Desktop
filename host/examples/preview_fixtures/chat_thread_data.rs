use sc_chat::envelope::{self, Content, Post};
use sc_chat::sc_chat_wire::prost::Message as _;
use sc_chat::store::{StoredContent, StoredMessage};
use sc_chat::testkit::PEER_DEVICE;
use sc_chat::{ConvId, MessageClass, Millis, RichText};
use uuid::Uuid;

use super::chat_thread_conv1::build_conv1;
use super::chat_thread_embeds::{build_conv2_embeds, build_conv3_thousand, build_public_thread};
use super::chat_thread_lounge::{build_public_history, build_saved};

pub const THREAD_CONV_1_LAST: i64 = 24;
pub const THREAD_CONV_2_LAST: i64 = 16;
pub const THREAD_CONV_3_COUNT: i64 = 1000;
pub const PUBLIC_LAST_SEQ: i64 = 360;

pub(super) fn msg_id(conv: ConvId, seq: i64) -> Uuid {
    Uuid::from_u128(conv.as_u128() ^ ((seq as u128) << 16) ^ 0x55AA)
}

fn encode_content(content: &Content) -> Vec<u8> {
    envelope::encode(content).unwrap().encode_to_vec()
}

pub(super) fn make_post(
    conv: ConvId,
    seq: i64,
    sender: &str,
    ts: Millis,
    expires_at: Option<Millis>,
    post: Post,
) -> StoredMessage {
    StoredMessage {
        conversation_id: conv,
        seq,
        client_id: msg_id(conv, seq),
        sender: sender.to_owned(),
        sender_device: Some(PEER_DEVICE),
        class: MessageClass::Post,
        epoch: 1,
        target_seq: None,
        ts,
        expires_at,
        local_only: false,
        content: StoredContent::Open(encode_content(&Content::Post(post))),
    }
}

pub(super) fn plain(text: &str) -> Post {
    Post {
        text: RichText {
            text: text.to_owned(),
            spans: Vec::new(),
        },
        reply_to: None,
        mentions: Vec::new(),
        embeds: Vec::new(),
        attachments: Vec::new(),
        forwarded_from: None,
        webhook: None,
    }
}

pub(super) fn react(
    conv: ConvId,
    seq: i64,
    sender: &str,
    target: i64,
    emoji: &str,
    ts: Millis,
) -> StoredMessage {
    StoredMessage {
        conversation_id: conv,
        seq,
        client_id: msg_id(conv, seq),
        sender: sender.to_owned(),
        sender_device: Some(PEER_DEVICE),
        class: MessageClass::React,
        epoch: 1,
        target_seq: Some(target),
        ts,
        expires_at: None,
        local_only: false,
        content: StoredContent::Open(encode_content(&Content::Reaction {
            target,
            emoji: emoji.to_owned(),
            on: true,
        })),
    }
}

pub(super) fn pin(conv: ConvId, seq: i64, sender: &str, target: i64, ts: Millis) -> StoredMessage {
    StoredMessage {
        conversation_id: conv,
        seq,
        client_id: msg_id(conv, seq),
        sender: sender.to_owned(),
        sender_device: Some(PEER_DEVICE),
        class: MessageClass::Pin,
        epoch: 1,
        target_seq: Some(target),
        ts,
        expires_at: None,
        local_only: false,
        content: StoredContent::Open(encode_content(&Content::Pin { target, on: true })),
    }
}

pub(super) fn edit(
    conv: ConvId,
    seq: i64,
    sender: &str,
    target: i64,
    text: &str,
    ts: Millis,
) -> StoredMessage {
    StoredMessage {
        conversation_id: conv,
        seq,
        client_id: msg_id(conv, seq),
        sender: sender.to_owned(),
        sender_device: Some(PEER_DEVICE),
        class: MessageClass::Edit,
        epoch: 1,
        target_seq: Some(target),
        ts,
        expires_at: None,
        local_only: false,
        content: StoredContent::Open(encode_content(&Content::Edit {
            target,
            text: RichText {
                text: text.to_owned(),
                spans: Vec::new(),
            },
        })),
    }
}

pub fn build_rich_threads(now: Millis) -> Vec<StoredMessage> {
    let mut out = Vec::with_capacity(1100);
    build_conv1(now, &mut out);
    build_conv2_embeds(now, &mut out);
    build_conv3_thousand(now, &mut out);
    build_public_history(now, &mut out);
    build_public_thread(now, &mut out);
    build_saved(now, &mut out);
    out
}
