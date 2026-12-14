use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};

use sc_app::{App, Builder};
use sc_rpc::RpcError;
use voice_engine::{Command, Source};

use super::link::Link;
use super::rpc_args::{
    VoiceAnswerArgs, VoiceApiKeyArgs, VoiceEndpointModelsArgs, VoiceEndpointTestArgs,
    VoiceHoldArgs, VoiceMeterArgs, VoiceModelArgs, VoicePreviewArgs, VoiceSourceArgs,
    VoiceTextArgs, VoiceUndoArgs, engine_source,
};
use super::{Running, Voice, access, devices, follow, models, previews};
use crate::chat::{VoiceEndpointModelsResult, VoiceEndpointTestResult};
use crate::history::VoiceSource;
use crate::ids::VoiceModelId;
use crate::live::{VoiceDevices, VoicePreview};
use crate::notice::{VoiceNoticeKind, emit_notice};

fn notify_err<T>(
    app: &App,
    kind: VoiceNoticeKind,
    res: Result<T, RpcError>,
) -> Result<T, RpcError> {
    if res.is_err() {
        emit_notice(app, kind);
    }
    res
}

fn running(app: &App) -> Result<Arc<Running>, RpcError> {
    app.state::<Voice>()
        .0
        .clone()
        .ok_or_else(|| RpcError::new("voice_unavailable", "the voice engine is not running"))
}

fn link(app: &App) -> Result<Arc<Link>, RpcError> {
    Ok(running(app)?.link.clone())
}

fn model_id_str(id: VoiceModelId) -> String {
    serde_json::to_value(id)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

pub async fn start_listening(app: &App, source: VoiceSource) -> Result<(), RpcError> {
    let link = link(app)?;
    link.cancel_chat();
    let ready = link.clone();
    tokio::task::spawn_blocking(move || devices::current(&ready))
        .await
        .map_err(|error| RpcError::internal(error.to_string()))?;
    link.send(Command::Start(engine_source(source)));
    Ok(())
}

pub fn stop_listening(app: &App) -> Result<(), RpcError> {
    let link = link(app)?;
    link.cancel_chat();
    link.send(Command::Stop);
    Ok(())
}

pub fn open_mic_access(app: &App) -> Result<(), RpcError> {
    let running = notify_err(app, VoiceNoticeKind::MicAccessFailed, running(app))?;
    access::mic(&running.link, running.opener.as_ref());
    Ok(())
}

pub fn download_model(app: &App, id: VoiceModelId) -> Result<(), RpcError> {
    let res = link(app).and_then(|l| models::download(&l, &model_id_str(id)));
    notify_err(app, VoiceNoticeKind::ModelDownloadFailed, res)
}

pub fn download_missing_models(app: &App) -> Result<(), RpcError> {
    let res = link(app).and_then(|l| models::download_missing(&l));
    notify_err(app, VoiceNoticeKind::ModelDownloadFailed, res)
}

pub async fn refresh_devices(app: &App) -> Result<VoiceDevices, RpcError> {
    let link = notify_err(app, VoiceNoticeKind::DevicesRescanFailed, link(app))?;
    let list = notify_err(
        app,
        VoiceNoticeKind::DevicesRescanFailed,
        tokio::task::spawn_blocking(move || devices::refresh(&link))
            .await
            .map_err(|error| RpcError::internal(error.to_string())),
    )?;
    Ok(devices::shape(&list))
}

pub fn close_island(app: &App) -> Result<(), RpcError> {
    link(app)?.island.close();
    Ok(())
}

pub fn set_headset_learn(app: &App, on: bool) -> Result<(), RpcError> {
    running(app)?.gestures.learn(on);
    Ok(())
}

pub fn play_preview(app: &App, voice: String) -> Result<(), RpcError> {
    let link = notify_err(app, VoiceNoticeKind::PreviewFailed, link(app))?;
    let clip = notify_err(
        app,
        VoiceNoticeKind::PreviewFailed,
        previews::clip(&voice).ok_or_else(|| RpcError::new(RpcError::BAD_ARGS, "unknown voice")),
    )?;
    *link
        .previewing
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(voice);
    link.send(Command::Preview(clip.to_vec()));
    Ok(())
}

pub fn stop_preview(app: &App) -> Result<(), RpcError> {
    let link = notify_err(app, VoiceNoticeKind::PreviewFailed, link(app))?;
    link.previewing
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    link.send(Command::Cancel);
    link.slices.preview.put(VoicePreview::default());
    Ok(())
}

pub fn register_methods(app: &mut Builder) {
    app.method("voice.start", start)
        .method("voice.press", press)
        .method("voice.release", release)
        .method("voice.stop", stop)
        .method("voice.cancel", cancel)
        .method("voice.text", text)
        .method("voice.answer", answer)
        .method("voice.meter", meter)
        .method("voice.devices_refresh", devices_refresh)
        .method("voice.model_download", model_download)
        .method("voice.models_download_missing", models_download_missing)
        .method("voice.model_cancel", model_cancel)
        .method("voice.model_delete", model_delete)
        .method("voice.preview", preview)
        .method("voice.preview_stop", preview_stop)
        .method("voice.headset_learn", headset_learn)
        .method("voice.headset_learn_stop", headset_learn_stop)
        .method("voice.mic_access", mic_access)
        .method("voice.undo", undo)
        .method("voice.island_hold", island_hold)
        .method("voice.island_close", island_close)
        .method("voice.chat_cancel", chat_cancel)
        .method("voice.llm_set_api_key", llm_set_api_key)
        .method("voice.llm_clear_api_key", llm_clear_api_key)
        .method("voice.llm_test_endpoint", llm_test_endpoint)
        .method("voice.llm_list_models", llm_list_models);
}

async fn start(app: App, args: VoiceSourceArgs) -> Result<(), RpcError> {
    start_listening(&app, args.source).await
}

async fn press(app: App, args: VoiceSourceArgs) -> Result<(), RpcError> {
    let link = link(&app)?;
    link.cancel_chat();
    link.send(Command::Press(engine_source(args.source)));
    Ok(())
}

async fn release(app: App, args: VoiceSourceArgs) -> Result<(), RpcError> {
    link(&app)?.send(Command::Release(engine_source(args.source)));
    Ok(())
}

async fn stop(app: App, _: ()) -> Result<(), RpcError> {
    stop_listening(&app)
}

async fn cancel(app: App, _: ()) -> Result<(), RpcError> {
    let link = link(&app)?;
    link.cancel_chat();
    link.send(Command::Cancel);
    Ok(())
}

async fn text(app: App, args: VoiceTextArgs) -> Result<(), RpcError> {
    let link = link(&app)?;
    link.cancel_chat();
    follow::settle(&link).await;
    link.send(Command::Text {
        text: args.text,
        source: Source::Typed,
    });
    Ok(())
}

async fn answer(app: App, args: VoiceAnswerArgs) -> Result<(), RpcError> {
    link(&app)?.send(Command::Answer(args.choice));
    Ok(())
}

async fn meter(app: App, args: VoiceMeterArgs) -> Result<(), RpcError> {
    let link = link(&app)?;
    link.meter.store(args.on, Ordering::Relaxed);
    let active = args.on && link.is_drawing();
    if active {
        let ready = link.clone();
        tokio::task::spawn_blocking(move || devices::current(&ready))
            .await
            .map_err(|error| RpcError::internal(error.to_string()))?;
    }
    link.send(Command::Meter(active));
    Ok(())
}

async fn devices_refresh(app: App, _: ()) -> Result<VoiceDevices, RpcError> {
    refresh_devices(&app).await
}

async fn model_download(app: App, args: VoiceModelArgs) -> Result<(), RpcError> {
    download_model(&app, args.id)
}

async fn models_download_missing(app: App, _: ()) -> Result<(), RpcError> {
    download_missing_models(&app)
}

async fn model_cancel(app: App, args: VoiceModelArgs) -> Result<(), RpcError> {
    let link = notify_err(&app, VoiceNoticeKind::ModelCancelFailed, link(&app))?;
    models::cancel(&link, &model_id_str(args.id));
    Ok(())
}

async fn model_delete(app: App, args: VoiceModelArgs) -> Result<(), RpcError> {
    let link = notify_err(&app, VoiceNoticeKind::ModelDeleteFailed, link(&app))?;
    let id = model_id_str(args.id);
    let res = tokio::task::spawn_blocking(move || models::delete(&link, &id))
        .await
        .map_err(|error| RpcError::internal(error.to_string()))
        .and_then(|inner| inner);
    notify_err(&app, VoiceNoticeKind::ModelDeleteFailed, res)
}

async fn preview(app: App, args: VoicePreviewArgs) -> Result<(), RpcError> {
    play_preview(&app, args.voice)
}

async fn preview_stop(app: App, _: ()) -> Result<(), RpcError> {
    stop_preview(&app)
}

async fn headset_learn(app: App, _: ()) -> Result<(), RpcError> {
    set_headset_learn(&app, true)
}

async fn headset_learn_stop(app: App, _: ()) -> Result<(), RpcError> {
    set_headset_learn(&app, false)
}

async fn mic_access(app: App, _: ()) -> Result<(), RpcError> {
    open_mic_access(&app)
}

async fn undo(app: App, args: VoiceUndoArgs) -> Result<bool, RpcError> {
    let link = notify_err(&app, VoiceNoticeKind::UndoFailed, link(&app))?;
    let answer = {
        let exec = link.exec.lock().unwrap_or_else(PoisonError::into_inner);
        notify_err(
            &app,
            VoiceNoticeKind::UndoFailed,
            exec.as_ref()
                .ok_or_else(|| RpcError::new("voice_unavailable", "commands are not running"))
                .map(|e| e.undo(args.id)),
        )?
    };
    let ok = notify_err(
        &app,
        VoiceNoticeKind::UndoFailed,
        answer
            .await
            .map_err(|error| RpcError::internal(error.to_string())),
    )?;
    if !ok {
        emit_notice(&app, VoiceNoticeKind::UndoFailed);
    }
    Ok(ok)
}

async fn island_hold(app: App, args: VoiceHoldArgs) -> Result<(), RpcError> {
    link(&app)?.island.hold(args.on);
    Ok(())
}

async fn island_close(app: App, _: ()) -> Result<(), RpcError> {
    close_island(&app)
}

async fn chat_cancel(app: App, _: ()) -> Result<(), RpcError> {
    link(&app)?.cancel_chat();
    Ok(())
}

pub fn set_llm_api_key(app: &App, key: &str) -> Result<(), RpcError> {
    let link = link(app)?;
    link.direct.set_api_key(key).map_err(RpcError::internal)?;
    link.publish_llm_status();
    Ok(())
}

pub fn clear_llm_api_key(app: &App) -> Result<(), RpcError> {
    let link = link(app)?;
    link.direct.clear_api_key().map_err(RpcError::internal)?;
    link.publish_llm_status();
    Ok(())
}

pub async fn test_llm_endpoint(
    app: &App,
    args: VoiceEndpointTestArgs,
) -> Result<VoiceEndpointTestResult, RpcError> {
    let direct = link(app)?.direct.clone();
    Ok(direct
        .test_endpoint(
            args.compat,
            &args.base_url,
            &args.model,
            args.api_key.as_deref(),
        )
        .await)
}

pub async fn list_llm_models(
    app: &App,
    args: VoiceEndpointModelsArgs,
) -> Result<VoiceEndpointModelsResult, RpcError> {
    let direct = link(app)?.direct.clone();
    let models = direct
        .list_models(args.compat, &args.base_url, args.api_key.as_deref())
        .await
        .map_err(|err| RpcError::new("endpoint_error", err))?;
    Ok(VoiceEndpointModelsResult { models })
}

async fn llm_set_api_key(app: App, args: VoiceApiKeyArgs) -> Result<(), RpcError> {
    set_llm_api_key(&app, &args.key)
}

async fn llm_clear_api_key(app: App, _: ()) -> Result<(), RpcError> {
    clear_llm_api_key(&app)
}

async fn llm_test_endpoint(
    app: App,
    args: VoiceEndpointTestArgs,
) -> Result<VoiceEndpointTestResult, RpcError> {
    test_llm_endpoint(&app, args).await
}

async fn llm_list_models(
    app: App,
    args: VoiceEndpointModelsArgs,
) -> Result<VoiceEndpointModelsResult, RpcError> {
    list_llm_models(&app, args).await
}
