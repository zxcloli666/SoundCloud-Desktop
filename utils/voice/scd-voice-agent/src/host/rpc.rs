use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};

use sc_app::{App, Builder};
use sc_rpc::RpcError;
use serde::Deserialize;
use ts_rs::TS;
use voice_engine::{Command, Source};

use super::link::Link;
use super::{Running, Voice, access, devices, follow, models, previews};
use crate::history::VoiceSource;
use crate::ids::VoiceModelId;
use crate::live::VoicePreview;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceSourceArgs {
    pub source: VoiceSource,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceTextArgs {
    pub text: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceAnswerArgs {
    pub choice: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceUndoArgs {
    pub id: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceHoldArgs {
    pub on: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceMeterArgs {
    pub on: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceModelArgs {
    pub id: VoiceModelId,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoicePreviewArgs {
    pub voice: String,
}

fn engine(source: VoiceSource) -> Source {
    match source {
        VoiceSource::Hotkey => Source::Hotkey,
        VoiceSource::Headset => Source::Headset,
        VoiceSource::Wake => Source::Wake,
        VoiceSource::Button => Source::Button,
        VoiceSource::Hud => Source::Hud,
        VoiceSource::Typed => Source::Typed,
    }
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
    link.send(Command::Start(engine(source)));
    Ok(())
}

pub fn stop_listening(app: &App) -> Result<(), RpcError> {
    let link = link(app)?;
    link.cancel_chat();
    link.send(Command::Stop);
    Ok(())
}

pub fn open_mic_access(app: &App) -> Result<(), RpcError> {
    let running = running(app)?;
    access::mic(&running.link, running.opener.as_ref());
    Ok(())
}

pub fn download_model(app: &App, id: VoiceModelId) -> Result<(), RpcError> {
    models::download(&link(app)?, &model_id_str(id))
}

pub fn close_island(app: &App) -> Result<(), RpcError> {
    link(app)?.island.close();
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
        .method("voice.model_download", model_download)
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
        .method("voice.chat_cancel", chat_cancel);
}

async fn start(app: App, args: VoiceSourceArgs) -> Result<(), RpcError> {
    start_listening(&app, args.source).await
}

async fn press(app: App, args: VoiceSourceArgs) -> Result<(), RpcError> {
    let link = link(&app)?;
    link.cancel_chat();
    link.send(Command::Press(engine(args.source)));
    Ok(())
}

async fn release(app: App, args: VoiceSourceArgs) -> Result<(), RpcError> {
    link(&app)?.send(Command::Release(engine(args.source)));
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

async fn model_download(app: App, args: VoiceModelArgs) -> Result<(), RpcError> {
    download_model(&app, args.id)
}

async fn model_cancel(app: App, args: VoiceModelArgs) -> Result<(), RpcError> {
    models::cancel(&*link(&app)?, &model_id_str(args.id));
    Ok(())
}

async fn model_delete(app: App, args: VoiceModelArgs) -> Result<(), RpcError> {
    let link = link(&app)?;
    let id = model_id_str(args.id);
    tokio::task::spawn_blocking(move || models::delete(&link, &id))
        .await
        .map_err(|error| RpcError::internal(error.to_string()))?
}

async fn preview(app: App, args: VoicePreviewArgs) -> Result<(), RpcError> {
    let link = link(&app)?;
    let clip = previews::clip(&args.voice)
        .ok_or_else(|| RpcError::new(RpcError::BAD_ARGS, "unknown voice"))?;
    *link
        .previewing
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(args.voice);
    link.send(Command::Preview(clip.to_vec()));
    Ok(())
}

async fn preview_stop(app: App, _: ()) -> Result<(), RpcError> {
    let link = link(&app)?;
    link.previewing
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    link.send(Command::Cancel);
    link.slices.preview.put(VoicePreview::default());
    Ok(())
}

async fn headset_learn(app: App, _: ()) -> Result<(), RpcError> {
    running(&app)?.gestures.learn(true);
    Ok(())
}

async fn headset_learn_stop(app: App, _: ()) -> Result<(), RpcError> {
    running(&app)?.gestures.learn(false);
    Ok(())
}

async fn mic_access(app: App, _: ()) -> Result<(), RpcError> {
    open_mic_access(&app)
}

async fn undo(app: App, args: VoiceUndoArgs) -> Result<bool, RpcError> {
    let link = link(&app)?;
    let answer = {
        let exec = link.exec.lock().unwrap_or_else(PoisonError::into_inner);
        exec.as_ref()
            .ok_or_else(|| RpcError::new("voice_unavailable", "commands are not running"))?
            .undo(args.id)
    };
    answer
        .await
        .map_err(|error| RpcError::internal(error.to_string()))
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
