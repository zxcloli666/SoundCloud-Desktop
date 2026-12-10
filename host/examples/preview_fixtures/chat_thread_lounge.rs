use sc_chat::envelope::Post;
use sc_chat::store::StoredMessage;
use sc_chat::testkit::ME;
use sc_chat::{ConvId, Millis};

use super::chat_data::{PUBLIC_CONV_ID, conv_id, user_id};
use super::chat_media::{STORAGE_ITEM_COUNT, attachment_for};
use super::chat_thread_data::{PUBLIC_LAST_SEQ, make_post, plain, react};
use super::chat_thread_embeds::{
    sample_playlist_embed, sample_room_embed, sample_track_embed, sample_user_embed,
};

pub const PUBLIC_UNREAD: u32 = 35;
const PUBLIC_TAIL: i64 = 9;
pub const SAVED_LAST_SEQ: i64 = 42;
pub const SAVED_LAST_TEXT: &str = "Master bus notes: -14 LUFS, gentle glue compression.";

const DAY_MS: i64 = 86_400_000;
const LOUNGE_IMG: usize = STORAGE_ITEM_COUNT + 1;
const SAVED_IMG: usize = LOUNGE_IMG + 40;

const LOUNGE: [&str; 14] = [
    "Who is around for the late set tonight?",
    "Just finished a pad patch with three detuned saws and a slow filter sweep.",
    "Tape saturation on the drum bus is doing a lot of the work here.",
    "Any tips for keeping a long reverb tail from muddying the mix?",
    "High-pass the return around 200 Hz and duck it under the vocal.",
    "That arp at the drop is so clean.",
    "Trying a 7/8 groove this week, feels odd in a good way.",
    "Mono below 120 Hz saved my last master.",
    "Anyone else sampling field recordings from the subway?",
    "New modular case arrived, first patch is pure chaos.",
    "Slow mode is on during live sets, take your time.",
    "The chord stabs in that second track remind me of old rave tapes.",
    "Sidechain the pads to the kick at a gentle ratio and the groove breathes.",
    "Good morning from the studio, coffee and a broken MIDI cable.",
];

const NOTES: [&str; 8] = [
    "Idea: start the intro with the filtered vocal chop, bring drums at bar 17.",
    "Mix checklist: gain staging, mono check, reference at -14 LUFS.",
    "Buy a spare power supply for the drum machine.",
    "Bass patch: square plus sub sine, glide 40 ms, cutoff on the mod wheel.",
    "Send the stems to Mila before Friday.",
    "Remember the chord voicing from the jam: Am9, Fmaj7, C/E, G6.",
    "Try the tape stop on the last bar only.",
    "Room tone recorded at 48 kHz, keep it under the breakdown.",
];

fn lounge_post(seq: i64) -> Post {
    let i = seq as usize;
    let text = LOUNGE[i % LOUNGE.len()];
    let long;
    let text = if seq % 5 == 0 {
        long = format!("{text} {}", LOUNGE[(i + 3) % LOUNGE.len()]);
        long.as_str()
    } else {
        text
    };
    match seq % 19 {
        3 => Post {
            embeds: vec![sample_track_embed()],
            ..plain(text)
        },
        8 => Post {
            attachments: vec![attachment_for(LOUNGE_IMG + i % 40)],
            ..plain(text)
        },
        13 => Post {
            attachments: vec![
                attachment_for(LOUNGE_IMG + i % 40),
                attachment_for(LOUNGE_IMG + (i + 1) % 40),
            ],
            ..plain(text)
        },
        16 => Post {
            embeds: vec![sample_playlist_embed()],
            ..plain(text)
        },
        _ => plain(text),
    }
}

pub fn build_public_history(now: Millis, out: &mut Vec<StoredMessage>) {
    let c = ConvId::from_u128(PUBLIC_CONV_ID);
    let first_tail = PUBLIC_LAST_SEQ - PUBLIC_TAIL + 1;
    let step = 4 * DAY_MS / first_tail;
    for seq in 1..first_tail {
        let sender = if seq % 7 == 0 {
            ME.to_owned()
        } else {
            user_id(1 + (seq as usize * 5) % 12)
        };
        let ts = now - 900_000 - (first_tail - seq) * step;
        out.push(make_post(c, seq, &sender, ts, None, lounge_post(seq)));
    }
}

fn saved_post(seq: i64) -> Post {
    let i = seq as usize;
    let note = NOTES[i % NOTES.len()];
    match seq % 8 {
        1 => Post {
            embeds: vec![sample_track_embed()],
            ..plain("")
        },
        2 => Post {
            embeds: vec![sample_playlist_embed()],
            ..plain(note)
        },
        3 => Post {
            attachments: vec![attachment_for(SAVED_IMG + i % 20)],
            ..plain("")
        },
        4 => Post {
            embeds: vec![sample_user_embed()],
            ..plain("")
        },
        5 => Post {
            attachments: vec![
                attachment_for(SAVED_IMG + i % 20),
                attachment_for(SAVED_IMG + (i + 1) % 20),
            ],
            ..plain(note)
        },
        6 => Post {
            embeds: vec![sample_room_embed()],
            ..plain("")
        },
        _ => plain(note),
    }
}

pub fn build_saved(now: Millis, out: &mut Vec<StoredMessage>) {
    let c = conv_id(0);
    let step = 3 * DAY_MS / SAVED_LAST_SEQ;
    for seq in 1..SAVED_LAST_SEQ - 1 {
        let ts = now - 600_000 - (SAVED_LAST_SEQ - seq) * step;
        out.push(make_post(c, seq, ME, ts, None, saved_post(seq)));
    }
    out.push(react(c, SAVED_LAST_SEQ - 1, ME, 3, "🔥", now - 300_000));
    out.push(make_post(
        c,
        SAVED_LAST_SEQ,
        ME,
        now - 120_000,
        None,
        plain(SAVED_LAST_TEXT),
    ));
}
