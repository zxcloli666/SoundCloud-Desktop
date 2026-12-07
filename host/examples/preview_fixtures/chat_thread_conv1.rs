use sc_chat::envelope::Post;
use sc_chat::store::{StoredContent, StoredMessage};
use sc_chat::testkit::{ME, PEER_DEVICE};
use sc_chat::{Forwarded, MessageClass, Millis, RichText, Span, SpanKind, SystemEvent, SystemKind};

use super::chat_data::{conv_id, user_id};
use super::chat_media::attachment_for;
use super::chat_thread_data::{edit, make_post, msg_id, pin, plain, react};
use super::chat_thread_embeds::sample_track_embed;

pub fn build_conv1(now: Millis, out: &mut Vec<StoredMessage>) {
    let c = conv_id(1);
    let peer = user_id(1);
    let yday = now - 86_400_000;

    out.push(make_post(
        c,
        1,
        &peer,
        yday - 600_000,
        None,
        plain("Hey! Did you bounce the final analog synth stem from last night?"),
    ));
    out.push(make_post(
        c,
        2,
        ME,
        yday - 540_000,
        None,
        Post {
            reply_to: Some(1),
            ..plain("Yes, pushed it through the tape bus at -14 LUFS.")
        },
    ));
    out.push(make_post(
        c,
        3,
        &peer,
        yday - 420_000,
        None,
        plain("Sounds clean! Pinning the checklist so we remember for tomorrow."),
    ));
    out.push(StoredMessage {
        conversation_id: c,
        seq: 4,
        client_id: msg_id(c, 4),
        sender: ME.to_owned(),
        sender_device: None,
        class: MessageClass::System,
        epoch: 0,
        target_seq: None,
        ts: now - 3_600_000,
        expires_at: None,
        local_only: false,
        content: StoredContent::System(SystemEvent {
            kind: SystemKind::Ttl,
            actor: Some(ME.to_owned()),
            target: None,
            name: None,
            ttl_s: Some(86_400),
            until: None,
            track: None,
            role: None,
            on: None,
        }),
    });
    let rich_text = "Check bold, italic, code, spoiler and https://bandcamp.com plus scd://invite?token=SYNTHCLUB99";
    out.push(make_post(
        c,
        5,
        &peer,
        now - 2_400_000,
        None,
        Post {
            text: RichText {
                text: rich_text.to_owned(),
                spans: vec![
                    Span {
                        start: 6,
                        len: 4,
                        kind: SpanKind::Bold,
                        url: None,
                        user_id: None,
                    },
                    Span {
                        start: 12,
                        len: 6,
                        kind: SpanKind::Italic,
                        url: None,
                        user_id: None,
                    },
                    Span {
                        start: 20,
                        len: 4,
                        kind: SpanKind::Code,
                        url: None,
                        user_id: None,
                    },
                    Span {
                        start: 26,
                        len: 7,
                        kind: SpanKind::Spoiler,
                        url: None,
                        user_id: None,
                    },
                ],
            },
            ..plain("")
        },
    ));
    out.push(make_post(
        c,
        6,
        &peer,
        now - 2_350_000,
        None,
        Post {
            forwarded_from: Some(Forwarded {
                user_id: user_id(2),
                name: "Kenji Sato".to_owned(),
                sent_at_ms: now - 7_200_000,
            }),
            ..plain("Weekend vinyl listening starts at 21:00 UTC.")
        },
    ));
    out.push(make_post(
        c,
        7,
        ME,
        now - 1_800_000,
        None,
        Post {
            embeds: vec![sample_track_embed()],
            ..plain("Listen to this transition right at 1:23:")
        },
    ));
    out.push(make_post(
        c,
        8,
        &peer,
        now - 1_500_000,
        None,
        Post {
            attachments: vec![
                attachment_for(1),
                attachment_for(2),
                attachment_for(3),
                attachment_for(4),
            ],
            ..plain("Patchbay photos from the studio")
        },
    ));
    out.push(make_post(
        c,
        17,
        ME,
        now - 640_000,
        None,
        Post {
            attachments: vec![attachment_for(5)],
            ..plain("")
        },
    ));
    out.push(make_post(
        c,
        18,
        &peer,
        now - 420_000,
        None,
        Post {
            attachments: vec![attachment_for(6), attachment_for(7), attachment_for(8)],
            ..plain("Evening lighting check on the decks")
        },
    ));
    out.push(StoredMessage {
        conversation_id: c,
        seq: 9,
        client_id: msg_id(c, 9),
        sender: peer.clone(),
        sender_device: Some(PEER_DEVICE),
        class: MessageClass::Post,
        epoch: 1,
        target_seq: None,
        ts: now - 1_200_000,
        expires_at: None,
        local_only: false,
        content: StoredContent::Deleted,
    });
    out.push(make_post(
        c,
        10,
        ME,
        now - 300_000,
        Some(now + 7_200_000),
        plain("Draft note before mastering pass"),
    ));
    out.push(edit(
        c,
        11,
        ME,
        10,
        "Final mastering note: gentle high-shelf boost at 12kHz.",
        now - 250_000,
    ));
    out.push(react(c, 12, &peer, 7, "❤️", now - 800_000));
    out.push(react(c, 13, ME, 7, "❤️", now - 790_000));
    out.push(react(c, 14, &peer, 7, "🔥", now - 780_000));
    out.push(pin(c, 15, ME, 3, now - 750_000));
    out.push(pin(c, 16, ME, 7, now - 740_000));
    out.push(make_post(
        c,
        22,
        &peer,
        now - 180_000,
        None,
        plain("Just opened the project — the sub bass translates cleanly on monitors."),
    ));
    out.push(make_post(
        c,
        23,
        &peer,
        now - 120_000,
        None,
        plain("Want to test the new intro in our room tonight?"),
    ));
    out.push(make_post(
        c,
        24,
        &peer,
        now - 45_000,
        None,
        Post {
            reply_to: Some(7),
            ..plain("That Nightcall section hits so hard on the club sub.")
        },
    ));
}
