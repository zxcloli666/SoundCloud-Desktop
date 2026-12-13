use scd_voice_agent::{
    VoiceDevice, VoiceDevices, VoiceHistoryRow, VoiceIntent, VoiceModelId, VoiceModelInfo,
    VoiceModelState, VoiceRowReply, VoiceRowResult, VoiceSource, VoiceToolMark,
};

pub fn sample_devices() -> VoiceDevices {
    let dev = |id: &str, name: &str, tr: &str, default, paired: Option<&str>| VoiceDevice {
        id: id.into(),
        name: name.into(),
        transport: tr.into(),
        default,
        paired: paired.map(str::to_owned),
    };
    VoiceDevices {
        inputs: vec![
            dev("mic-builtin", "MacBook Mic", "builtin", true, None),
            dev("mic-bt", "AirPods Pro", "bluetooth", false, Some("out-bt")),
        ],
        outputs: vec![
            dev("out-builtin", "Speakers", "builtin", true, None),
            dev("out-bt", "AirPods Pro", "bluetooth", false, Some("mic-bt")),
        ],
    }
}

pub fn sample_model(
    id: VoiceModelId,
    size: u64,
    done: u64,
    state: VoiceModelState,
) -> VoiceModelInfo {
    VoiceModelInfo {
        id,
        kind: "tts".into(),
        language: "ru".into(),
        size,
        done,
        state,
        license: "MIT".into(),
        needed: true,
        listen: false,
    }
}

pub fn mark(tool: &str) -> VoiceToolMark {
    VoiceToolMark {
        tool: tool.into(),
        ok: true,
        intent: Some(VoiceIntent::Like),
        kind: None,
        text: Some(tool.into()),
    }
}

pub fn row(id: &str, undoable: bool, marks: Vec<VoiceToolMark>) -> VoiceHistoryRow {
    let reply = (!marks.is_empty()).then(|| VoiceRowReply {
        voice: "loli".into(),
        text: "Done!".into(),
        marks,
        failed: None,
    });
    VoiceHistoryRow {
        id: id.into(),
        at: 1_700_000_000_000,
        source: VoiceSource::Wake,
        heard: "like".into(),
        intents: vec![VoiceIntent::Like],
        label: "Liked".into(),
        result: VoiceRowResult::Replied,
        undoable,
        reply,
    }
}
