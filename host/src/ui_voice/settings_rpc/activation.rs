use sc_app::App;
use sc_rpc::RpcError;
use scd_hotkeys::{ChordProblem, DomChord, HotkeyAction, build_accelerator};
use scd_settings::DesktopSettingsHandle;
use scd_voice_agent::{
    Voice, VoiceActivationPatch, VoiceHandle, VoiceHeadsetGesture, VoiceNoticeKind, VoicePatch,
    emit_notice,
};

use crate::ui_shell::{ToastTone, push_toast};

use super::super::VoiceUiController;
use super::super::build_parts::missing_needed_models;
use super::super::settings_card_types::{
    VoiceHeadsetEnabledArgs, VoiceHeadsetGestureArgs, VoiceRecordHotkeyArgs,
};
use super::super::settings_types::VoiceHotkeyProblemView;

pub(crate) async fn turn_on(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<VoiceHandle>().patch(VoicePatch {
        enabled: Some(true),
        ..VoicePatch::default()
    })?;
    if app.state::<Voice>().0.is_some() {
        let _ = scd_voice_agent::download_missing_models(&app);
    }
    Ok(())
}

pub(crate) async fn download_missing(app: App, _: ()) -> Result<(), RpcError> {
    if app.state::<Voice>().0.is_some() {
        return scd_voice_agent::download_missing_models(&app);
    }
    for id in missing_needed_models(app.store()) {
        scd_voice_agent::download_model(&app, id)?;
    }
    Ok(())
}

pub(crate) async fn record_hotkey(app: App, args: VoiceRecordHotkeyArgs) -> Result<bool, RpcError> {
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

pub(crate) async fn clear_hotkey(app: App, _: ()) -> Result<(), RpcError> {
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

pub(crate) async fn clear_hotkey_problem(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<VoiceUiController>()
        .set_hotkey_problem(&app, None);
    Ok(())
}

pub(crate) async fn set_headset_enabled(
    app: App,
    args: VoiceHeadsetEnabledArgs,
) -> Result<(), RpcError> {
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

pub(crate) async fn set_headset_gesture(
    app: App,
    args: VoiceHeadsetGestureArgs,
) -> Result<(), RpcError> {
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
