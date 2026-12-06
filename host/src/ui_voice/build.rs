use sc_app::Store;
use scd_voice_agent::chat::{Failure, failure_of};
use scd_voice_agent::{
    ACCESS_KEY, CONFIG_KEY, DEFAULT_VOICE, ISLAND_KEY, PREVIEW_KEY, REPLY_KEY, STATE_KEY, UNDO_KEY,
    UNDO_WINDOW_MS, VoiceChatPhase, VoiceErrorCode, VoiceIslandView, VoicePhase, voice_gender,
    voice_id_of,
};
use serde_json::Value;

use super::build_parts::{build_download, read_value};
use super::parse::parse_island_view;
use super::types::{UiRoute, VoiceErrorFix, VoiceIslandUiView, VoiceMicUiView};

pub(crate) use super::build_parts::{
    ReplyTracker, build_heard, build_reply, is_model_ready, missing_needed_models,
};

fn parse_phase(value: Option<&Value>) -> VoicePhase {
    match value
        .and_then(|v| v.get("phase"))
        .and_then(Value::as_str)
        .unwrap_or("idle")
    {
        "listening" => VoicePhase::Listening,
        "thinking" => VoicePhase::Thinking,
        "asking" => VoicePhase::Asking,
        "speaking" => VoicePhase::Speaking,
        _ => VoicePhase::Idle,
    }
}

fn has_mic_privacy_url() -> bool {
    cfg!(any(target_os = "macos", target_os = "windows"))
}

pub(crate) fn fix_for(code: VoiceErrorCode) -> VoiceErrorFix {
    match code {
        VoiceErrorCode::NotStar => VoiceErrorFix::Star,
        VoiceErrorCode::MicDenied if has_mic_privacy_url() => VoiceErrorFix::Privacy,
        VoiceErrorCode::MicDenied | VoiceErrorCode::MicLost => VoiceErrorFix::PickMic,
        VoiceErrorCode::NoModels | VoiceErrorCode::ModelCorrupt => VoiceErrorFix::Download,
        VoiceErrorCode::EngineMissing => VoiceErrorFix::RetryEngine,
        VoiceErrorCode::MicBusy | VoiceErrorCode::Network | VoiceErrorCode::AsrFailed => {
            VoiceErrorFix::RetryListen
        }
        VoiceErrorCode::TtsFailed => VoiceErrorFix::PickVoice,
    }
}

pub(crate) fn build_mic(store: &Store) -> VoiceMicUiView {
    let star = read_value(store, ACCESS_KEY)
        .and_then(|v| v.get("star").and_then(Value::as_bool))
        .unwrap_or(false);
    let enabled = read_value(store, CONFIG_KEY)
        .and_then(|v| v.get("enabled").and_then(Value::as_bool))
        .unwrap_or(false);
    let state = read_value(store, STATE_KEY);
    let phase = parse_phase(state.as_ref());
    VoiceMicUiView {
        visible: star && enabled,
        listening: phase == VoicePhase::Listening,
        busy: phase == VoicePhase::Thinking,
        phase,
    }
}

pub(crate) fn build_island(store: &Store, route: &UiRoute) -> VoiceIslandUiView {
    let island = read_value(store, ISLAND_KEY);
    let view = island
        .as_ref()
        .and_then(|v| v.get("view"))
        .and_then(parse_island_view)
        .unwrap_or(VoiceIslandView::Hidden);
    let held = island
        .as_ref()
        .and_then(|v| v.get("held").and_then(Value::as_bool))
        .unwrap_or(false);
    let state = read_value(store, STATE_KEY);
    let phase = parse_phase(state.as_ref());
    let follow = state
        .as_ref()
        .and_then(|v| v.get("follow").and_then(Value::as_bool))
        .unwrap_or(false);
    let talking = state
        .as_ref()
        .and_then(|v| v.get("talking").and_then(Value::as_bool))
        .unwrap_or(false);
    let input = state
        .as_ref()
        .and_then(|v| v.get("input").and_then(Value::as_str).map(str::to_owned));
    let previewing = read_value(store, PREVIEW_KEY)
        .and_then(|v| v.get("playing").and_then(Value::as_str).map(str::to_owned))
        .is_some();
    let cfg = read_value(store, CONFIG_KEY);
    let raw_voice = cfg
        .as_ref()
        .and_then(|v| v.pointer("/speak/voice").and_then(Value::as_str))
        .unwrap_or(DEFAULT_VOICE);
    let voice_id = voice_id_of(raw_voice);
    let voice_gender = voice_gender(raw_voice);
    let speaking = phase == VoicePhase::Speaking && !previewing;
    let coming = phase == VoicePhase::Thinking
        && matches!(
            &view,
            VoiceIslandView::Chat {
                phase: VoiceChatPhase::Done,
                ..
            }
        )
        && !previewing;
    let following = follow && phase == VoicePhase::Listening;

    let undo_active = read_value(store, UNDO_KEY)
        .and_then(|v| v.get("id").and_then(Value::as_str).map(str::to_owned));
    let undo_id = match (&view, undo_active.as_deref()) {
        (VoiceIslandView::Done { id, undo: true, .. }, Some(active)) if active == id => {
            Some(id.clone())
        }
        (
            VoiceIslandView::Chat {
                phase: VoiceChatPhase::Done,
                undo: Some(id),
                ..
            },
            Some(active),
        ) if active == id => Some(id.clone()),
        _ => None,
    };

    let fix = match &view {
        VoiceIslandView::Error { code } => Some(fix_for(*code)),
        _ => None,
    };
    let chat_failure = match &view {
        VoiceIslandView::Chat {
            phase: VoiceChatPhase::Failed,
            ..
        } => read_value(store, REPLY_KEY)
            .and_then(|v| v.get("failed").and_then(Value::as_str).map(failure_of))
            .or(Some(Failure::Lost)),
        _ => None,
    };

    let on_voice_settings =
        route.page == "settings" && route.settings_section.as_deref() == Some("voice");
    let download = if view == VoiceIslandView::Hidden && !on_voice_settings {
        build_download(store)
    } else {
        None
    };
    let shown = view != VoiceIslandView::Hidden || download.is_some();
    if !shown {
        return VoiceIslandUiView::default();
    }

    VoiceIslandUiView {
        shown,
        view,
        download,
        voice_id,
        voice_gender,
        speaking,
        coming,
        following,
        talking,
        input,
        undo_id,
        undo_ms: UNDO_WINDOW_MS as u32,
        held,
        mac: cfg!(target_os = "macos"),
        fix,
        chat_failure,
    }
}
