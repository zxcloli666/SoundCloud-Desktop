use sc_app::App;
use sc_rpc::RpcError;
use scd_voice_agent::{
    DEVICES_KEY, Slices, Voice, VoiceDevices, VoiceHandle, VoiceListenPatch, VoicePatch,
    VoiceSpeakMode, VoiceSpeakPatch, voice_str,
};

use super::super::VoiceUiController;
use super::super::build_parts::read_value;
use super::super::settings_build_cards::chosen_mic_ids;
use super::super::settings_card_types::{
    VoiceRescanArgs, VoiceSpeakModeArgs, VoiceToggleMicDeviceArgs, VoiceTogglePreviewArgs,
};

pub(crate) async fn toggle_mic_device(
    app: App,
    args: VoiceToggleMicDeviceArgs,
) -> Result<(), RpcError> {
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

pub(crate) async fn rescan_devices(
    app: App,
    args: Option<VoiceRescanArgs>,
) -> Result<(), RpcError> {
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

pub(crate) async fn set_speak_mode(app: App, args: VoiceSpeakModeArgs) -> Result<(), RpcError> {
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

pub(crate) async fn toggle_preview(app: App, args: VoiceTogglePreviewArgs) -> Result<(), RpcError> {
    let id = voice_str(args.voice).to_owned();
    let playing = app.state::<Slices>().preview.get().playing;
    if playing.as_deref() == Some(id.as_str()) {
        scd_voice_agent::stop_preview(&app)
    } else {
        scd_voice_agent::play_preview(&app, id)
    }
}
