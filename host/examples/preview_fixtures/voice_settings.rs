use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use sc_app::App;
use scd_voice_agent::{
    Slices, VoiceAccess, VoiceActivationPatch, VoiceAddress, VoiceDevices, VoiceFollowPatch,
    VoiceGender, VoiceHandle, VoiceHeadsetGesture, VoiceHistoryRow, VoiceIntent, VoiceLevel,
    VoiceListenMode, VoiceListenPatch, VoiceListenerPatch, VoiceMic, VoiceModelProgress,
    VoiceModelState, VoiceModels, VoicePatch, VoicePhase, VoicePreview, VoiceRelationPatch,
    VoiceRelationRole, VoiceRowResult, VoiceSource, VoiceSpeakMode, VoiceSpeakPatch, VoiceState,
    VoiceWakePatch,
};

use super::voice_settings_data::{now_ms, sample_devices, sample_models, seed_history_and_wake};

static MODEL_DONE: AtomicU64 = AtomicU64::new(412_000_000);
static HIST_SEQ: AtomicU64 = AtomicU64::new(100);

pub fn apply_settings_mode(app: &App, mode: &str) -> bool {
    let slices = app.state::<Slices>();
    let handle = app.state::<VoiceHandle>();
    match mode {
        "settings" => {
            MODEL_DONE.store(412_000_000, Ordering::Relaxed);
            slices.access.put(VoiceAccess {
                star: true,
                mic: VoiceMic::Granted,
                models_ready: true,
                needed: Vec::new(),
            });
            slices.state.put(VoiceState {
                phase: VoicePhase::Idle,
                ..VoiceState::default()
            });
            slices.devices.put(sample_devices());
            let _ = handle.patch(VoicePatch {
                enabled: Some(true),
                llm: Some(true),
                activation: Some(VoiceActivationPatch {
                    hotkey: Some(Some("Alt+Space".into())),
                    hold: Some(true),
                    headset: Some(VoiceHeadsetGesture::Double),
                    wake: Some(VoiceWakePatch {
                        on: Some(true),
                        sensitivity: Some(0.55),
                    }),
                }),
                listen: Some(VoiceListenPatch {
                    mode: Some(VoiceListenMode::Chosen),
                    devices: Some(vec!["mic-builtin".into(), "mic-bt".into()]),
                }),
                speak: Some(VoiceSpeakPatch {
                    voice: Some("loli".into()),
                    server: Some(true),
                    mode: Some(VoiceSpeakMode::Device),
                    device: Some(Some("out-bt".into())),
                    ..VoiceSpeakPatch::default()
                }),
                follow: Some(VoiceFollowPatch {
                    after: Some(5.0),
                    talk: Some(20.0),
                }),
                listener: Some(VoiceListenerPatch {
                    name: Some("Alex".into()),
                    gender: Some(Some(VoiceGender::Male)),
                    address: Some(Some(VoiceAddress::Informal)),
                }),
                relation: Some(VoiceRelationPatch {
                    role: Some(Some(VoiceRelationRole::Own)),
                    own: Some("Playful synthwave curator who keeps replies short".into()),
                }),
                ..VoicePatch::default()
            });
            handle.clear_notes();
            let _ = handle.remember_note("Prefers late-night synthwave and ambient mixes");
            let _ = handle.remember_note("Never skip tracks before the first chorus");
            let _ = handle.remember_note("Lower volume after midnight");
            slices.models.put(VoiceModels {
                models: sample_models(412_000_000),
            });
            slices.progress.set(
                "qwen-loli",
                VoiceModelProgress {
                    state: VoiceModelState::Downloading,
                    done: 412_000_000,
                    total: 980_000_000,
                },
            );
            slices.preview.put(VoicePreview { playing: None });
            seed_history_and_wake(app);
            true
        }
        "settings_locked" => {
            slices.access.put(VoiceAccess {
                star: false,
                mic: VoiceMic::Granted,
                models_ready: true,
                needed: Vec::new(),
            });
            true
        }
        "settings_denied" => {
            apply_settings_mode(app, "settings");
            slices.access.put(VoiceAccess {
                star: true,
                mic: VoiceMic::Denied,
                models_ready: true,
                needed: Vec::new(),
            });
            true
        }
        "settings_empty_mics" => {
            apply_settings_mode(app, "settings");
            slices.devices.put(VoiceDevices::default());
            true
        }
        _ => false,
    }
}

pub fn spawn_meter_ticks(app: App, duration_secs: u64) {
    let slices = app.state::<Slices>().clone();
    let rt = app.runtime().clone();
    let count = (duration_secs * 1000 / 33) as usize;
    rt.spawn(async move {
        let inputs = ["mic-builtin", "mic-usb", "mic-bt"];
        for i in 0..count {
            if app.drawing() {
                for (j, input) in inputs.iter().enumerate() {
                    let phase = ((i + j * 11) % 30) as f32 / 30.0;
                    let rms = 0.08 + (phase * std::f32::consts::TAU).sin().abs() * 0.55;
                    slices.level.emit(&VoiceLevel {
                        input: (*input).to_owned(),
                        rms,
                    });
                }
            }
            tokio::time::sleep(Duration::from_millis(33)).await;
        }
    });
}

pub fn step_model_tick(app: &App) {
    let cur = MODEL_DONE.load(Ordering::Relaxed);
    let next = if cur + 48_000_000 >= 960_000_000 {
        120_000_000
    } else {
        cur + 48_000_000
    };
    MODEL_DONE.store(next, Ordering::Relaxed);
    app.state::<Slices>().progress.set(
        "qwen-loli",
        VoiceModelProgress {
            state: VoiceModelState::Downloading,
            done: next,
            total: 980_000_000,
        },
    );
}

pub fn set_preview(app: &App, playing: Option<String>) {
    let slices = app.state::<Slices>().clone();
    let on = playing.is_some();
    slices.preview.put(VoicePreview { playing });
    if on {
        app.runtime().spawn(async move {
            for i in 0..15 {
                let rms = 0.2 + ((i * 5 % 10) as f32) * 0.06;
                slices.level.emit(&VoiceLevel {
                    input: "speech".into(),
                    rms,
                });
                tokio::time::sleep(Duration::from_millis(40)).await;
            }
        });
    }
}

pub fn append_history(app: &App) {
    let seq = HIST_SEQ.fetch_add(1, Ordering::Relaxed);
    app.state::<VoiceHandle>().add_row(VoiceHistoryRow {
        id: format!("hist-{seq}"),
        at: now_ms(),
        source: VoiceSource::Hotkey,
        heard: format!("queue track #{seq}"),
        intents: vec![VoiceIntent::QueueAdd],
        label: "Queued HOME — Resonance".into(),
        result: VoiceRowResult::Done,
        undoable: false,
        reply: None,
    });
}
