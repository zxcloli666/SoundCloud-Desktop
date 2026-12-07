use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::App;
use scd_voice_agent::{
    Slices, VoiceDevice, VoiceDevices, VoiceHandle, VoiceHistoryRow, VoiceIntent, VoiceModelId,
    VoiceModelInfo, VoiceModelState, VoiceRowReply, VoiceRowResult, VoiceSource, VoiceToolMark,
    VoiceUndo,
};

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn sample_devices() -> VoiceDevices {
    let dev =
        |id: &str, name: &str, transport: &str, default: bool, paired: Option<&str>| VoiceDevice {
            id: id.into(),
            name: name.into(),
            transport: transport.into(),
            default,
            paired: paired.map(str::to_owned),
        };
    VoiceDevices {
        inputs: vec![
            dev(
                "mic-builtin",
                "MacBook Pro Microphone",
                "builtin",
                true,
                None,
            ),
            dev("mic-usb", "Shure MV7 USB", "usb", false, None),
            dev(
                "mic-bt",
                "AirPods Pro Hands-Free",
                "bluetooth",
                false,
                Some("out-bt"),
            ),
        ],
        outputs: vec![
            dev("out-builtin", "MacBook Pro Speakers", "builtin", true, None),
            dev("out-bt", "AirPods Pro", "bluetooth", false, Some("mic-bt")),
        ],
    }
}

pub fn sample_models(loli_done: u64) -> Vec<VoiceModelInfo> {
    let info =
        |id, kind: &str, lang: &str, size, done, state, lic: &str, needed, listen| VoiceModelInfo {
            id,
            kind: kind.into(),
            language: lang.into(),
            size,
            done,
            state,
            license: lic.into(),
            needed,
            listen,
        };
    vec![
        info(
            VoiceModelId::SileroVad,
            "vad",
            "any",
            1_800_000,
            1_800_000,
            VoiceModelState::Ready,
            "MIT",
            true,
            true,
        ),
        info(
            VoiceModelId::AsrRuGiga,
            "asr",
            "ru",
            245_000_000,
            245_000_000,
            VoiceModelState::Ready,
            "MIT",
            true,
            true,
        ),
        info(
            VoiceModelId::QwenLoli,
            "tts",
            "ru",
            980_000_000,
            loli_done,
            VoiceModelState::Downloading,
            "own",
            true,
            false,
        ),
        info(
            VoiceModelId::QwenCodec,
            "tts",
            "any",
            320_000_000,
            148_000_000,
            VoiceModelState::Partial,
            "Apache-2.0",
            true,
            false,
        ),
        info(
            VoiceModelId::Kokoro,
            "tts",
            "en",
            168_000_000,
            0,
            VoiceModelState::Corrupt,
            "Apache-2.0",
            false,
            false,
        ),
        info(
            VoiceModelId::QwenMoriarty,
            "tts",
            "ru",
            980_000_000,
            0,
            VoiceModelState::Missing,
            "own",
            false,
            false,
        ),
    ]
}

pub fn seed_history_and_wake(app: &App) {
    let handle = app.state::<VoiceHandle>();
    let now = now_ms();
    handle.clear_history();
    let rows = vec![
        VoiceHistoryRow {
            id: "hist-1".into(),
            at: now - 35 * 60_000,
            source: VoiceSource::Hotkey,
            heard: "volume 60".into(),
            intents: vec![VoiceIntent::VolumeSet],
            label: "Volume 60%".into(),
            result: VoiceRowResult::Done,
            undoable: false,
            reply: None,
        },
        VoiceHistoryRow {
            id: "hist-2".into(),
            at: now - 24 * 60_000,
            source: VoiceSource::Headset,
            heard: "skip track".into(),
            intents: vec![VoiceIntent::Next],
            label: "Next track".into(),
            result: VoiceRowResult::Done,
            undoable: false,
            reply: None,
        },
        VoiceHistoryRow {
            id: "hist-3".into(),
            at: now - 16 * 60_000,
            source: VoiceSource::Typed,
            heard: "find something unknown".into(),
            intents: vec![VoiceIntent::Play],
            label: "Nothing found".into(),
            result: VoiceRowResult::NotFound,
            undoable: false,
            reply: None,
        },
        VoiceHistoryRow {
            id: "hist-4".into(),
            at: now - 10 * 60_000,
            source: VoiceSource::Wake,
            heard: "tell me about Nightcall".into(),
            intents: Vec::new(),
            label: "Replied".into(),
            result: VoiceRowResult::Replied,
            undoable: false,
            reply: Some(VoiceRowReply {
                voice: "loli".into(),
                text: "Nightcall by Kavinsky is a 2010 synthwave classic, co-produced with Guy-Manuel from Daft Punk.".into(),
                marks: vec![
                    VoiceToolMark {
                        tool: "like".into(),
                        ok: true,
                        intent: Some(VoiceIntent::Like),
                        kind: None,
                        text: Some("Liked".into()),
                    },
                    VoiceToolMark {
                        tool: "effect".into(),
                        ok: true,
                        intent: None,
                        kind: None,
                        text: Some("Slowed + reverb".into()),
                    },
                ],
                failed: None,
            }),
        },
        VoiceHistoryRow {
            id: "hist-5".into(),
            at: now - 4 * 60_000,
            source: VoiceSource::Typed,
            heard: "play Kavinsky Nightcall".into(),
            intents: vec![VoiceIntent::Play, VoiceIntent::Like],
            label: "Kavinsky — Nightcall".into(),
            result: VoiceRowResult::Done,
            undoable: true,
            reply: None,
        },
    ];
    for row in rows {
        handle.add_row(row);
    }
    app.state::<Slices>().undo.put(Some(VoiceUndo {
        id: "hist-5".into(),
        until: now + 300_000,
    }));

    for (hours_ago, ok) in [
        (21, true),
        (18, true),
        (18, false),
        (14, true),
        (11, true),
        (8, true),
        (8, true),
        (5, false),
        (3, true),
        (1, true),
        (0, true),
    ] {
        handle.mark_wake_at(now - hours_ago * 3_600_000, ok);
    }
}
