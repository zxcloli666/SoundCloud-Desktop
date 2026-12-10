use sc_chat::envelope::Post;
use sc_chat::store::StoredMessage;
use sc_chat::testkit::ME;
use sc_chat::{ConvId, Embed, EmbedKind, EmbedTrack, Millis, RoomInvite};

use super::chat_data::{PUBLIC_CONV_ID, conv_id, user_id};
use super::chat_thread_data::{PUBLIC_LAST_SEQ, THREAD_CONV_3_COUNT, make_post, plain, react};

fn cover(slug: &str) -> String {
    format!("https://i1.sndcdn.com/artworks-{slug}-t200x200.png")
}

pub fn sample_track_embed() -> Embed {
    Embed {
        kind: EmbedKind::Track,
        urn: "soundcloud:tracks:101".to_owned(),
        permalink: "https://soundcloud.com/preview/nightcall".to_owned(),
        secret_token: None,
        title: "Kavinsky - Nightcall".to_owned(),
        artist: Some("Kavinsky".to_owned()),
        artwork_url: Some(cover("nightcall")),
        duration_ms: Some(258_000),
        access: None,
        at_ms: Some(83_000),
        tracks: Vec::new(),
        room: None,
    }
}

pub fn sample_playlist_embed() -> Embed {
    Embed {
        kind: EmbedKind::Playlist,
        urn: "soundcloud:playlists:301".to_owned(),
        permalink: "https://soundcloud.com/preview/sets/midnight-synth".to_owned(),
        secret_token: None,
        title: "Midnight Synthwave".to_owned(),
        artist: Some("Mila Novak".to_owned()),
        artwork_url: Some(cover("resonance")),
        duration_ms: Some(913_000),
        access: None,
        at_ms: None,
        tracks: vec![
            EmbedTrack {
                urn: "soundcloud:tracks:101".to_owned(),
                title: "Kavinsky - Nightcall".to_owned(),
                artist: "Kavinsky".to_owned(),
                duration_ms: 258_000,
                artwork_url: Some(cover("nightcall")),
            },
            EmbedTrack {
                urn: "soundcloud:tracks:102".to_owned(),
                title: "Lorn - Acid Rain".to_owned(),
                artist: "Lorn".to_owned(),
                duration_ms: 204_000,
                artwork_url: Some(cover("acid-rain")),
            },
            EmbedTrack {
                urn: "soundcloud:tracks:103".to_owned(),
                title: "Burial - Archangel".to_owned(),
                artist: "Burial".to_owned(),
                duration_ms: 239_000,
                artwork_url: Some(cover("archangel")),
            },
            EmbedTrack {
                urn: "soundcloud:tracks:104".to_owned(),
                title: "HOME - Resonance".to_owned(),
                artist: "HOME".to_owned(),
                duration_ms: 212_000,
                artwork_url: Some(cover("resonance")),
            },
        ],
        room: None,
    }
}

pub fn sample_user_embed() -> Embed {
    Embed {
        kind: EmbedKind::User,
        urn: "soundcloud:users:501".to_owned(),
        permalink: "https://soundcloud.com/mila-novak".to_owned(),
        secret_token: None,
        title: "Mila Novak".to_owned(),
        artist: Some("Synth Producer · Berlin".to_owned()),
        artwork_url: Some(cover("acid-rain")),
        duration_ms: None,
        access: None,
        at_ms: None,
        tracks: Vec::new(),
        room: None,
    }
}

pub fn sample_room_embed() -> Embed {
    Embed {
        kind: EmbedKind::RoomInvite,
        urn: "soundcloud:rooms:SYNT42".to_owned(),
        permalink: String::new(),
        secret_token: None,
        title: "Midnight Synth Session".to_owned(),
        artist: Some("Mila Novak".to_owned()),
        artwork_url: Some(cover("im-god")),
        duration_ms: None,
        access: None,
        at_ms: None,
        tracks: Vec::new(),
        room: Some(RoomInvite {
            code: "SYNT42".to_owned(),
            title: Some("Midnight Synth Session".to_owned()),
            host: "Mila Novak".to_owned(),
        }),
    }
}

pub fn build_conv2_embeds(now: Millis, out: &mut Vec<StoredMessage>) {
    let c = conv_id(2);
    out.push(make_post(
        c,
        11,
        &user_id(1),
        now - 900_000,
        None,
        Post {
            embeds: vec![sample_track_embed()],
            ..plain("Reference track for tonight's synth lead:")
        },
    ));
    out.push(make_post(
        c,
        12,
        &user_id(2),
        now - 660_000,
        None,
        Post {
            embeds: vec![sample_playlist_embed()],
            ..plain("Collected all four midnight sketches in one playlist:")
        },
    ));
    out.push(make_post(
        c,
        13,
        &user_id(3),
        now - 420_000,
        None,
        Post {
            embeds: vec![sample_user_embed()],
            ..plain("Follow Mila's SoundCloud for the modular patch notes:")
        },
    ));
    out.push(make_post(
        c,
        14,
        ME,
        now - 240_000,
        None,
        Post {
            embeds: vec![sample_room_embed()],
            ..plain("Hop into the listening room when ready!")
        },
    ));
    out.push(react(c, 15, &user_id(1), 14, "🔥", now - 180_000));
    out.push(make_post(
        c,
        16,
        &user_id(4),
        now - 90_000,
        None,
        plain("Joining right after I plug in the headphones."),
    ));
}

pub fn build_conv3_thousand(now: Millis, out: &mut Vec<StoredMessage>) {
    let c = conv_id(3);
    let peer = user_id(3);
    let samples = [
        "Quick test note on the kick drum transient.",
        "Just finished dialing in the analog tape delay, the feedback tail sits behind the snare without muddying the vocal chop.",
        "Check bar 33 when you open the stems — added a subtle Juno arpeggio panned 30% left and widened the chorus on the pad.",
        "Sounds awesome!",
    ];
    for seq in 1..=THREAD_CONV_3_COUNT {
        let sender = if seq % 3 == 0 { ME } else { peer.as_str() };
        let offset_ms = (THREAD_CONV_3_COUNT - seq) * 45_000;
        let body = format!("#{seq} {}", samples[(seq as usize) % samples.len()]);
        out.push(make_post(
            c,
            seq,
            sender,
            now - offset_ms,
            None,
            plain(&body),
        ));
    }
}

pub fn build_public_thread(now: Millis, out: &mut Vec<StoredMessage>) {
    let c = ConvId::from_u128(PUBLIC_CONV_ID);
    let base = PUBLIC_LAST_SEQ - 8;
    let lines = [
        (
            base,
            user_id(1),
            "Welcome to the Friday synth lounge! Drop your favorite late-night tracks.",
        ),
        (
            base + 1,
            user_id(2),
            "Spinning classic analog electro and deep ambient all evening.",
        ),
        (
            base + 2,
            user_id(3),
            "Anyone tried layering a sub sine under a distorted 808?",
        ),
        (
            base + 3,
            ME.to_owned(),
            "Sidechain the sub lightly to the kick at 2:1 and high-pass the top layer at 90Hz.",
        ),
        (
            base + 4,
            user_id(5),
            "Great tip! That cleaned up my low end instantly.",
        ),
        (
            base + 6,
            user_id(1),
            "Reminder: slow mode is set to 15s during live sets so everyone can read.",
        ),
        (
            base + 8,
            user_id(4),
            "Anyone spinning analog synths tonight?",
        ),
    ];
    for (seq, sender, body) in lines {
        let ts = now - (PUBLIC_LAST_SEQ - seq) * 90_000;
        out.push(make_post(c, seq, &sender, ts, None, plain(body)));
    }
    out.push(make_post(
        c,
        base + 5,
        &user_id(2),
        now - 270_000,
        None,
        Post {
            embeds: vec![sample_track_embed()],
            ..plain("Playing this classic while patching:")
        },
    ));
    out.push(react(
        c,
        base + 7,
        &user_id(1),
        base + 5,
        "🔥",
        now - 110_000,
    ));
}
