use sc_app::Store;
use scd_voice_agent::chat::failure_of;
use scd_voice_agent::{
    ACCESS_KEY, CHAT_KEY, CREDIT_GROUPS, DEFAULT_VOICE, DEVICES_KEY, HISTORY_KEY, ISLAND_KEY,
    NAME_MAX, NOTE_MAX, NOTES_CAP, NOTES_KEY, OWN_MAX, STATE_KEY, UNDO_KEY, VOICE_CATALOG,
    VoiceDevices, VoiceErrorCode, VoiceHistoryRow, VoiceIslandView, VoiceListenMode, VoiceMode,
    VoicePhase, credits, has_server_voice, role_address, voice_gender, voice_id_of,
};
use serde_json::Value;

use super::build_parts::{read_value, to_mark_view};
use super::parse::parse_island_view;
use super::settings_build::{models_listen_ready, parse_error_code, parse_phase, read_config};
use super::settings_card_types::{
    VoiceHistoryReplyUi, VoiceHistoryRowUi, VoiceHistorySettingsUiView, VoiceMicItemUi,
    VoiceMicsSettingsUiView, VoiceOutputItemUi, VoiceTileUi, VoiceVoicesSettingsUiView,
    VoiceYouSettingsUiView,
};
use super::settings_types::{
    HISTORY_SHOWN_DEFAULT, VoiceCreditGroupUi, VoiceCreditsSettingsUiView,
    VoiceMemorySettingsUiView,
};

const MAX_LABELLED_MARKS: usize = 2;

fn read_devices(store: &Store) -> VoiceDevices {
    read_value(store, DEVICES_KEY)
        .and_then(|v| serde_json::from_value::<VoiceDevices>(v).ok())
        .unwrap_or_default()
}

pub(crate) fn chosen_mic_ids(devices: &VoiceDevices, chosen: &[String]) -> Vec<String> {
    if !chosen.is_empty() {
        return chosen.to_vec();
    }
    devices
        .inputs
        .iter()
        .find(|d| d.default)
        .or_else(|| devices.inputs.first())
        .map(|d| vec![d.id.clone()])
        .unwrap_or_default()
}

pub(crate) fn build_mics(store: &Store, rescanning: bool) -> VoiceMicsSettingsUiView {
    let cfg = read_config(store);
    let devices = read_devices(store);
    let access_denied = read_value(store, ACCESS_KEY)
        .and_then(|v| v.get("mic").and_then(Value::as_str).map(str::to_owned))
        .as_deref()
        == Some("denied");
    let state_denied =
        parse_error_code(read_value(store, STATE_KEY).as_ref()) == Some(VoiceErrorCode::MicDenied);
    let island_denied = read_value(store, ISLAND_KEY)
        .and_then(|v| v.get("view").and_then(parse_island_view))
        == Some(VoiceIslandView::Error {
            code: VoiceErrorCode::MicDenied,
        });
    let chosen = chosen_mic_ids(&devices, &cfg.listen.devices);
    let is_chosen = cfg.listen.mode == VoiceListenMode::Chosen;
    let inputs = devices
        .inputs
        .into_iter()
        .map(|d| {
            let bluetooth = d.transport == "bluetooth";
            let on = !is_chosen || chosen.iter().any(|id| id == &d.id);
            VoiceMicItemUi {
                id: d.id,
                name: d.name,
                transport: d.transport,
                default: d.default,
                bluetooth,
                on,
                can_toggle: is_chosen,
                bt_warning: bluetooth && on,
            }
        })
        .collect();
    VoiceMicsSettingsUiView {
        mode: cfg.listen.mode,
        echo: cfg.echo,
        denied: access_denied || state_denied || island_denied,
        has_privacy_url: cfg!(any(target_os = "macos", target_os = "windows")),
        inputs,
        rescanning,
    }
}

pub(crate) fn build_voices(store: &Store) -> VoiceVoicesSettingsUiView {
    let cfg = read_config(store);
    let devices = read_devices(store);
    let selected = voice_id_of(&cfg.speak.voice);
    let has_server = has_server_voice(&cfg.speak.voice);
    let voices = VOICE_CATALOG
        .iter()
        .map(|meta| VoiceTileUi {
            id: meta.kind,
            model: meta.model,
            langs: meta.langs.to_vec(),
            tags: meta.tags.iter().map(|t| (*t).to_owned()).collect(),
            has_server: meta.server,
            served: cfg.speak.server && meta.server,
        })
        .collect();
    let outputs = devices
        .outputs
        .into_iter()
        .map(|o| VoiceOutputItemUi {
            selected: cfg.speak.device.as_deref() == Some(o.id.as_str()),
            id: o.id,
            name: o.name,
            default: o.default,
        })
        .collect();
    VoiceVoicesSettingsUiView {
        mode: cfg.mode,
        server_locked: matches!(cfg.mode, VoiceMode::Server | VoiceMode::Hybrid),
        selected,
        has_server,
        server: cfg.speak.server,
        speed: cfg.speak.speed,
        pitch: cfg.speak.pitch,
        duck: cfg.duck,
        replies: cfg.speak.replies,
        speak_mode: cfg.speak.mode,
        speak_device: cfg.speak.device,
        outputs,
        voices,
    }
}

pub(crate) fn build_you(store: &Store) -> VoiceYouSettingsUiView {
    let cfg = read_config(store);
    let state = read_value(store, STATE_KEY);
    let phase = parse_phase(state.as_ref());
    let engine_missing = parse_error_code(state.as_ref()) == Some(VoiceErrorCode::EngineMissing);
    let can_talk = cfg.enabled && models_listen_ready(store) && !engine_missing;
    let raw_voice = if cfg.speak.voice.is_empty() {
        DEFAULT_VOICE
    } else {
        &cfg.speak.voice
    };
    VoiceYouSettingsUiView {
        mode: cfg.mode,
        llm: cfg.mode != VoiceMode::Pc || cfg.llm,
        can_talk,
        say_hi_busy: matches!(phase, VoicePhase::Listening | VoicePhase::Thinking),
        voice_gender: voice_gender(raw_voice),
        listener_gender: cfg.listener.gender,
        listener_address: cfg.listener.address,
        implied_address: role_address(cfg.relation.role),
        listener_name: cfg.listener.name,
        name_max: NAME_MAX as u32,
        role: cfg.relation.role,
        own: cfg.relation.own,
        own_max: OWN_MAX as u32,
        notes_cap: NOTES_CAP as u32,
        note_max: NOTE_MAX as u32,
    }
}

pub(crate) fn build_history(store: &Store) -> VoiceHistorySettingsUiView {
    let cfg = read_config(store);
    let state = read_value(store, STATE_KEY);
    let engine_missing = parse_error_code(state.as_ref()) == Some(VoiceErrorCode::EngineMissing);
    let can_talk = cfg.enabled && models_listen_ready(store) && !engine_missing;
    let undo_active = read_value(store, UNDO_KEY)
        .and_then(|v| v.get("id").and_then(Value::as_str).map(str::to_owned));
    let rows = read_value(store, HISTORY_KEY)
        .and_then(|v| serde_json::from_value::<Vec<VoiceHistoryRow>>(v).ok())
        .unwrap_or_default()
        .into_iter()
        .map(|row| {
            let undoable = row.undoable && undo_active.as_deref() == Some(row.id.as_str());
            let reply = row.reply.map(|rep| {
                let marks: Vec<_> = rep.marks.into_iter().map(to_mark_view).collect();
                let show_labels = marks.len() <= MAX_LABELLED_MARKS;
                VoiceHistoryReplyUi {
                    voice: voice_id_of(&rep.voice),
                    text: rep.text,
                    marks,
                    show_labels,
                    failure: rep.failed.as_deref().map(failure_of),
                }
            });
            VoiceHistoryRowUi {
                id: row.id,
                at: row.at,
                source: row.source,
                heard: row.heard,
                intents: row.intents,
                label: row.label,
                result: row.result,
                undoable,
                reply,
            }
        })
        .collect();
    VoiceHistorySettingsUiView {
        can_talk,
        shown_default: HISTORY_SHOWN_DEFAULT,
        rows,
    }
}

pub(crate) fn build_memory(store: &Store) -> VoiceMemorySettingsUiView {
    let notes = read_value(store, NOTES_KEY)
        .and_then(|v| serde_json::from_value::<Vec<String>>(v).ok())
        .unwrap_or_default();
    let armed = read_value(store, CHAT_KEY)
        .and_then(|v| v.get("disarm_until").cloned())
        .is_some_and(|v| !v.is_null());
    let count = notes.len() as u32;
    let cap = NOTES_CAP as u32;
    VoiceMemorySettingsUiView {
        notes,
        count,
        cap,
        note_max: NOTE_MAX as u32,
        full: count >= cap,
        armed,
    }
}

pub(crate) fn build_credits() -> VoiceCreditsSettingsUiView {
    let all = credits();
    let total = all.len() as u32;
    let groups = CREDIT_GROUPS
        .into_iter()
        .map(|group| VoiceCreditGroupUi {
            group,
            items: all.iter().filter(|c| c.group == group).cloned().collect(),
        })
        .collect();
    VoiceCreditsSettingsUiView { total, groups }
}
