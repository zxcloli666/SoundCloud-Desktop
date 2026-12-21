use sc_app::Store;
use scd_voice_agent::{
    ACTIVATION_KEY, HEADSET_LEARN_FOR, VoiceEchoMode, VoiceHeadsetGesture, VoiceHotkey, VoiceMode,
    WAKE_KEY,
};
use serde_json::Value;

use super::build_parts::read_value;
use super::settings_build::read_config;
use super::settings_types::{
    VoiceActivationSettingsUiView, VoiceHeadsetPhase, VoiceHotkeyProblemView, VoiceTimeoutOptionUi,
    VoiceWakeHourUi,
};

const FOLLOW_AFTER_OPTIONS: [u32; 3] = [0, 5, 10];
const FOLLOW_TALK_OPTIONS: [u32; 3] = [10, 20, 40];

fn timeout_options(values: &[u32], active: u32) -> Vec<VoiceTimeoutOptionUi> {
    values
        .iter()
        .map(|&seconds| VoiceTimeoutOptionUi {
            seconds,
            selected: seconds == active,
        })
        .collect()
}

pub(crate) fn build_activation(
    store: &Store,
    hotkey_problem: Option<VoiceHotkeyProblemView>,
    headset_open: bool,
) -> VoiceActivationSettingsUiView {
    let cfg = read_config(store);
    let act = read_value(store, ACTIVATION_KEY);
    let hotkey_status = act
        .as_ref()
        .and_then(|v| v.get("hotkey"))
        .and_then(|v| serde_json::from_value::<Option<VoiceHotkey>>(v.clone()).ok())
        .flatten();
    let learn_val = act.as_ref().and_then(|v| v.get("headset_learn"));
    let learning = learn_val.is_some_and(|v| !v.is_null());
    let saw_single = learn_val.and_then(|v| v.get("saw")).and_then(Value::as_str) == Some("single");
    let headset_bound = act
        .as_ref()
        .and_then(|v| v.get("headset_bound"))
        .and_then(|v| serde_json::from_value::<Option<VoiceHeadsetGesture>>(v.clone()).ok())
        .flatten();
    let headset = cfg.activation.headset;
    let headset_phase = if learning {
        if saw_single {
            VoiceHeadsetPhase::Single
        } else {
            VoiceHeadsetPhase::Learning
        }
    } else if headset == VoiceHeadsetGesture::Off {
        if headset_open {
            VoiceHeadsetPhase::Missed
        } else {
            VoiceHeadsetPhase::Off
        }
    } else if headset_bound == Some(headset) {
        VoiceHeadsetPhase::Learned
    } else {
        VoiceHeadsetPhase::Bound
    };
    let headset_dots = match headset {
        VoiceHeadsetGesture::Double | VoiceHeadsetGesture::Next => 2,
        VoiceHeadsetGesture::Triple | VoiceHeadsetGesture::Previous => 3,
        VoiceHeadsetGesture::Off => 0,
    };
    let (wake_names, wake_false_today, raw_hours) = read_wake_parts(store);
    let peak = raw_hours
        .iter()
        .map(|(ok, bad)| ok.saturating_add(*bad))
        .max()
        .unwrap_or(0)
        .max(1);
    let wake_hours = raw_hours
        .into_iter()
        .map(|(ok, bad)| VoiceWakeHourUi {
            ok_pct: ((ok * 100) / peak).min(100) as u8,
            bad_pct: ((bad * 100) / peak).min(100) as u8,
        })
        .collect();
    VoiceActivationSettingsUiView {
        hotkey: cfg.activation.hotkey,
        hold: cfg.activation.hold,
        hotkey_status,
        hotkey_problem,
        headset,
        headset_on: headset != VoiceHeadsetGesture::Off || headset_open || learning,
        headset_phase,
        headset_learn_ms: HEADSET_LEARN_FOR.as_millis() as u32,
        headset_dots,
        wake_supported: cfg.mode != VoiceMode::Server,
        wake_on: cfg.activation.wake.on,
        wake_sensitivity: cfg.activation.wake.sensitivity,
        echo_off: cfg.echo == VoiceEchoMode::Off,
        wake_names,
        wake_false_today,
        wake_false_warn: wake_false_today > 2,
        wake_hours,
        follow_after: cfg.follow.after.round().max(0.0) as u32,
        follow_after_options: timeout_options(
            &FOLLOW_AFTER_OPTIONS,
            cfg.follow.after.round().max(0.0) as u32,
        ),
        follow_talk: cfg.follow.talk.round().max(0.0) as u32,
        follow_talk_options: timeout_options(
            &FOLLOW_TALK_OPTIONS,
            cfg.follow.talk.round().max(0.0) as u32,
        ),
    }
}

fn read_wake_parts(store: &Store) -> (Vec<String>, u32, Vec<(u32, u32)>) {
    let Some(v) = read_value(store, WAKE_KEY) else {
        return (Vec::new(), 0, vec![(0, 0); 24]);
    };
    let names = v
        .get("names")
        .and_then(|n| serde_json::from_value::<Vec<String>>(n.clone()).ok())
        .unwrap_or_default();
    let false_today = v.get("false_today").and_then(Value::as_u64).unwrap_or(0) as u32;
    let hours = v
        .get("hours")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|h| {
                    (
                        h.get("ok").and_then(Value::as_u64).unwrap_or(0) as u32,
                        h.get("bad").and_then(Value::as_u64).unwrap_or(0) as u32,
                    )
                })
                .collect()
        })
        .unwrap_or_else(|| vec![(0, 0); 24]);
    (names, false_today, hours)
}
