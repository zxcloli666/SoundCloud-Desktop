use sc_app::{App, Builder};
use sc_rpc::RpcError;
use scd_hotkeys::{ChordProblem, DomChord, HotkeyAction, build_accelerator};
use scd_settings::DesktopSettingsHandle;
use scd_voice_agent::{
    DEVICES_KEY, Slices, Voice, VoiceActivationPatch, VoiceDevices, VoiceEndpointModelsArgs,
    VoiceEndpointModelsResult, VoiceEndpointPatch, VoiceEndpointTestArgs, VoiceEndpointTestResult,
    VoiceHandle, VoiceHeadsetGesture, VoiceListenPatch, VoiceLlmPatch, VoiceNoticeKind, VoicePatch,
    VoiceSpeakMode, VoiceSpeakPatch, emit_notice, voice_str,
};

use crate::ui_shell::{ToastTone, push_toast};

use super::VoiceUiController;
use super::build_parts::{missing_needed_models, read_value};
use super::settings_build_cards::chosen_mic_ids;
use super::settings_card_types::{
    VoiceHeadsetEnabledArgs, VoiceHeadsetGestureArgs, VoiceRecordHotkeyArgs, VoiceRescanArgs,
    VoiceSpeakModeArgs, VoiceToggleMicDeviceArgs, VoiceTogglePreviewArgs,
};
use super::settings_mode::{
    VoiceEndpointSaveArgs, VoiceLlmSourceArgs, VoiceModeArgs, VoiceSelectQwenArgs,
};
use super::settings_types::VoiceHotkeyProblemView;

pub(crate) fn register_settings_methods(app: &mut Builder) {
    app.method("ui.voice_turn_on", turn_on)
        .method("ui.voice_download_missing", download_missing)
        .method("ui.voice_set_mode", set_mode)
        .method("ui.voice_set_llm_source", set_llm_source)
        .method("ui.voice_select_qwen", select_qwen)
        .method("ui.voice_save_endpoint", save_endpoint)
        .method("ui.voice_clear_api_key", clear_api_key)
        .method("ui.voice_test_endpoint", test_endpoint)
        .method("ui.voice_list_models", list_models)
        .method("ui.voice_record_hotkey", record_hotkey)
        .method("ui.voice_clear_hotkey", clear_hotkey)
        .method("ui.voice_clear_hotkey_problem", clear_hotkey_problem)
        .method("ui.voice_set_headset_enabled", set_headset_enabled)
        .method("ui.voice_set_headset_gesture", set_headset_gesture)
        .method("ui.voice_toggle_mic_device", toggle_mic_device)
        .method("ui.voice_rescan_devices", rescan_devices)
        .method("ui.voice_set_speak_mode", set_speak_mode)
        .method("ui.voice_toggle_preview", toggle_preview);
}

async fn turn_on(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<VoiceHandle>().patch(VoicePatch {
        enabled: Some(true),
        ..VoicePatch::default()
    })?;
    if app.state::<Voice>().0.is_some() {
        let _ = scd_voice_agent::download_missing_models(&app);
    }
    Ok(())
}

async fn download_missing(app: App, _: ()) -> Result<(), RpcError> {
    if app.state::<Voice>().0.is_some() {
        return scd_voice_agent::download_missing_models(&app);
    }
    for id in missing_needed_models(app.store()) {
        scd_voice_agent::download_model(&app, id)?;
    }
    Ok(())
}

async fn record_hotkey(app: App, args: VoiceRecordHotkeyArgs) -> Result<bool, RpcError> {
    let ctrl = app.state::<VoiceUiController>().clone();
    let chord = DomChord {
        code: args.code,
        ctrl: args.ctrl,
        alt: args.alt,
        shift: args.shift,
        meta: args.meta,
    };
    let accelerator = match build_accelerator(&chord) {
        Ok(accelerator) => accelerator,
        Err(problem) => {
            ctrl.set_hotkey_problem(
                &app,
                Some(VoiceHotkeyProblemView {
                    problem,
                    duplicate_action: None,
                }),
            );
            return Ok(false);
        }
    };
    let desktop = app.state::<DesktopSettingsHandle>().get();
    if desktop.global_hotkeys_enabled
        && let Some(owner) = HotkeyAction::ALL
            .into_iter()
            .find(|action| desktop.global_hotkeys.get(*action) == accelerator)
    {
        ctrl.set_hotkey_problem(
            &app,
            Some(VoiceHotkeyProblemView {
                problem: ChordProblem::Duplicate,
                duplicate_action: Some(owner),
            }),
        );
        return Ok(false);
    }
    ctrl.set_hotkey_problem(&app, None);
    let handle = app.state::<VoiceHandle>();
    let prev = handle.config().activation.hotkey;
    let res = handle.patch(VoicePatch {
        activation: Some(VoiceActivationPatch {
            hotkey: Some(Some(accelerator)),
            ..VoiceActivationPatch::default()
        }),
        ..VoicePatch::default()
    });
    match res {
        Ok(_) => {
            if let Err(err) = handle.flush().await {
                let _ = handle.patch(VoicePatch {
                    activation: Some(VoiceActivationPatch {
                        hotkey: Some(prev),
                        ..VoiceActivationPatch::default()
                    }),
                    ..VoicePatch::default()
                });
                emit_notice(&app, VoiceNoticeKind::HotkeyFailed);
                return Err(RpcError::internal(err.to_string()));
            }
            push_toast(&app, ToastTone::Ok, "hotkeys.saved", None);
            Ok(true)
        }
        Err(err) => {
            emit_notice(&app, VoiceNoticeKind::HotkeyFailed);
            Err(err)
        }
    }
}

async fn clear_hotkey(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<VoiceUiController>()
        .set_hotkey_problem(&app, None);
    app.state::<VoiceHandle>().patch(VoicePatch {
        activation: Some(VoiceActivationPatch {
            hotkey: Some(None),
            ..VoiceActivationPatch::default()
        }),
        ..VoicePatch::default()
    })?;
    Ok(())
}

async fn clear_hotkey_problem(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<VoiceUiController>()
        .set_hotkey_problem(&app, None);
    Ok(())
}

async fn set_headset_enabled(app: App, args: VoiceHeadsetEnabledArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<VoiceUiController>().clone();
    if args.on {
        ctrl.set_headset_open(&app, true);
        let _ = scd_voice_agent::set_headset_learn(&app, true);
    } else {
        ctrl.set_headset_open(&app, false);
        let _ = scd_voice_agent::set_headset_learn(&app, false);
        app.state::<VoiceHandle>().patch(VoicePatch {
            activation: Some(VoiceActivationPatch {
                headset: Some(VoiceHeadsetGesture::Off),
                ..VoiceActivationPatch::default()
            }),
            ..VoicePatch::default()
        })?;
    }
    Ok(())
}

async fn set_headset_gesture(app: App, args: VoiceHeadsetGestureArgs) -> Result<(), RpcError> {
    let ctrl = app.state::<VoiceUiController>().clone();
    ctrl.set_headset_open(&app, args.gesture != VoiceHeadsetGesture::Off);
    let _ = scd_voice_agent::set_headset_learn(&app, false);
    app.state::<VoiceHandle>().patch(VoicePatch {
        activation: Some(VoiceActivationPatch {
            headset: Some(args.gesture),
            ..VoiceActivationPatch::default()
        }),
        ..VoicePatch::default()
    })?;
    Ok(())
}

async fn toggle_mic_device(app: App, args: VoiceToggleMicDeviceArgs) -> Result<(), RpcError> {
    let handle = app.state::<VoiceHandle>();
    let cfg = handle.config();
    let devices = read_value(app.store(), DEVICES_KEY)
        .and_then(|v| serde_json::from_value::<VoiceDevices>(v).ok())
        .unwrap_or_default();
    let chosen = chosen_mic_ids(&devices, &cfg.listen.devices);
    let next: Vec<String> = if chosen.iter().any(|id| id == &args.id) {
        chosen.into_iter().filter(|id| id != &args.id).collect()
    } else {
        let mut list = chosen;
        list.push(args.id);
        list
    };
    if next.is_empty() {
        return Ok(());
    }
    handle.patch(VoicePatch {
        listen: Some(VoiceListenPatch {
            devices: Some(next),
            ..VoiceListenPatch::default()
        }),
        ..VoicePatch::default()
    })?;
    Ok(())
}

async fn rescan_devices(app: App, args: Option<VoiceRescanArgs>) -> Result<(), RpcError> {
    if args.is_some_and(|a| a.silent) && app.state::<Voice>().0.is_none() {
        return Ok(());
    }
    let ctrl = app.state::<VoiceUiController>().clone();
    if !ctrl.set_rescanning(&app, true) {
        return Ok(());
    }
    let res = scd_voice_agent::refresh_devices(&app).await.map(|_| ());
    ctrl.set_rescanning(&app, false);
    res
}

async fn set_speak_mode(app: App, args: VoiceSpeakModeArgs) -> Result<(), RpcError> {
    let handle = app.state::<VoiceHandle>();
    let cfg = handle.config();
    let device = if args.mode == VoiceSpeakMode::Device && cfg.speak.device.is_none() {
        let devices = read_value(app.store(), DEVICES_KEY)
            .and_then(|v| serde_json::from_value::<VoiceDevices>(v).ok())
            .unwrap_or_default();
        devices
            .outputs
            .iter()
            .find(|o| o.default)
            .or_else(|| devices.outputs.first())
            .map(|o| o.id.clone())
    } else {
        cfg.speak.device
    };
    handle.patch(VoicePatch {
        speak: Some(VoiceSpeakPatch {
            mode: Some(args.mode),
            device: Some(device),
            ..VoiceSpeakPatch::default()
        }),
        ..VoicePatch::default()
    })?;
    Ok(())
}

async fn toggle_preview(app: App, args: VoiceTogglePreviewArgs) -> Result<(), RpcError> {
    let id = voice_str(args.voice).to_owned();
    let playing = app.state::<Slices>().preview.get().playing;
    if playing.as_deref() == Some(id.as_str()) {
        scd_voice_agent::stop_preview(&app)
    } else {
        scd_voice_agent::play_preview(&app, id)
    }
}

async fn set_mode(app: App, args: VoiceModeArgs) -> Result<(), RpcError> {
    app.state::<VoiceHandle>().patch(VoicePatch {
        mode: Some(args.mode),
        ..VoicePatch::default()
    })?;
    Ok(())
}

async fn set_llm_source(app: App, args: VoiceLlmSourceArgs) -> Result<(), RpcError> {
    app.state::<VoiceHandle>().patch(VoicePatch {
        custom_llm: Some(VoiceLlmPatch {
            source: Some(args.source),
            ..VoiceLlmPatch::default()
        }),
        ..VoicePatch::default()
    })?;
    Ok(())
}

async fn select_qwen(app: App, args: VoiceSelectQwenArgs) -> Result<(), RpcError> {
    if !args.id.is_qwen_llm() {
        return Err(RpcError::new(RpcError::BAD_ARGS, "not a qwen llm model"));
    }
    app.state::<VoiceHandle>().patch(VoicePatch {
        custom_llm: Some(VoiceLlmPatch {
            qwen_model: Some(args.id.as_str().to_owned()),
            ..VoiceLlmPatch::default()
        }),
        ..VoicePatch::default()
    })?;
    Ok(())
}

async fn save_endpoint(app: App, args: VoiceEndpointSaveArgs) -> Result<(), RpcError> {
    app.state::<VoiceHandle>().patch(VoicePatch {
        custom_llm: Some(VoiceLlmPatch {
            endpoint: Some(VoiceEndpointPatch {
                compat: Some(args.compat),
                base_url: Some(args.base_url),
                model: Some(args.model),
            }),
            ..VoiceLlmPatch::default()
        }),
        ..VoicePatch::default()
    })?;
    if let Some(key) = args.api_key {
        if app.state::<Voice>().0.is_none() {
            return Err(RpcError::internal("voice host unavailable"));
        }
        scd_voice_agent::set_llm_api_key(&app, &key)?;
    }
    Ok(())
}

async fn clear_api_key(app: App, _: ()) -> Result<(), RpcError> {
    if app.state::<Voice>().0.is_some() {
        scd_voice_agent::clear_llm_api_key(&app)?;
    }
    Ok(())
}

async fn test_endpoint(
    app: App,
    args: VoiceEndpointTestArgs,
) -> Result<VoiceEndpointTestResult, RpcError> {
    scd_voice_agent::test_llm_endpoint(&app, args).await
}

async fn list_models(
    app: App,
    args: VoiceEndpointModelsArgs,
) -> Result<VoiceEndpointModelsResult, RpcError> {
    scd_voice_agent::list_llm_models(&app, args).await
}
