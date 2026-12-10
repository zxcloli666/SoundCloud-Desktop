use sc_chat::envelope::Post;
use sc_chat::store::StoredMessage;
use sc_chat::testkit::ME;
use sc_chat::{ConvId, Millis};

use super::chat_data::conv_id;
use super::chat_media::{STORAGE_ITEM_COUNT, attachment_for, media_uuid, thumb_uuid};
use super::chat_room_data::ROOM_CONV_ID;
use super::chat_storage::StoredRow;
use super::chat_thread_data::{make_post, plain};

pub const GONE_CONV_ID: u128 = 0x9999;
const DUP_PICTURES: [usize; 2] = [STORAGE_ITEM_COUNT + 1, STORAGE_ITEM_COUNT + 7];
const DUP_BYTES: [u64; 2] = [65_536, 69_632];

pub fn dup_mode() -> bool {
    std::env::var("SCD_PREVIEW_STORAGE").ok().as_deref() == Some("dup")
}

pub fn reserved() -> u64 {
    if dup_mode() { 0 } else { 2_400_000 }
}

pub fn rows(now: Millis) -> Vec<StoredRow> {
    if dup_mode() {
        return dup_rows(now);
    }
    let convs = spread_convs();
    let mut rows = Vec::with_capacity(STORAGE_ITEM_COUNT);
    for i in 1..=STORAGE_ITEM_COUNT {
        let conv = if i <= 8 {
            conv_id(1)
        } else {
            convs[(i - 9) % convs.len()]
        };
        let chats = if i % 7 == 0 {
            3
        } else if i % 4 == 0 {
            2
        } else {
            1
        };
        rows.push(StoredRow {
            id: media_uuid(i),
            thumb_id: Some(thumb_uuid(i)),
            kind: "image",
            conv,
            bytes: 48_000 + ((i as u64 * 7_919) % 420_000),
            chats,
            at: now - (i as i64) * 35_000,
            deleted: false,
        });
    }
    rows
}

fn dup_rows(now: Millis) -> Vec<StoredRow> {
    let convs = [ConvId::from_u128(ROOM_CONV_ID), conv_id(0)];
    let ages = [3_600_000, 60_000];
    (0..2)
        .map(|i| StoredRow {
            id: media_uuid(DUP_PICTURES[i]),
            thumb_id: None,
            kind: "backdrop",
            conv: convs[i],
            bytes: DUP_BYTES[i],
            chats: 1,
            at: now - ages[i],
            deleted: false,
        })
        .collect()
}

fn spread_convs() -> [ConvId; 6] {
    [
        conv_id(2),
        conv_id(4),
        conv_id(5),
        conv_id(6),
        conv_id(8),
        ConvId::from_u128(GONE_CONV_ID),
    ]
}

pub fn seed_messages(now: Millis, out: &mut Vec<StoredMessage>) {
    if dup_mode() {
        let convs = [ConvId::from_u128(ROOM_CONV_ID), conv_id(0)];
        for (conv, n) in convs.into_iter().zip(DUP_PICTURES) {
            out.push(make_post(
                conv,
                50_000,
                ME,
                now - 3_600_000,
                None,
                Post {
                    attachments: vec![attachment_for(n)],
                    ..plain("")
                },
            ));
        }
        return;
    }
    let mut by_conv: std::collections::BTreeMap<ConvId, Vec<usize>> = Default::default();
    for i in 9..=STORAGE_ITEM_COUNT {
        let convs = spread_convs();
        by_conv
            .entry(convs[(i - 9) % convs.len()])
            .or_default()
            .push(i);
    }
    for (conv, indices) in by_conv {
        for (seq, chunk) in (50_000i64..).zip(indices.chunks(10)) {
            let attachments = chunk.iter().map(|&n| attachment_for(n)).collect();
            out.push(make_post(
                conv,
                seq,
                ME,
                now - (chunk[0] as i64) * 35_000,
                None,
                Post {
                    attachments,
                    ..plain("")
                },
            ));
        }
    }
}
