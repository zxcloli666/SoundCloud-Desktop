use std::sync::mpsc::channel;
use std::sync::{Arc, PoisonError};
use std::time::{Duration, Instant};

use sc_rpc::RpcError;
use voice_engine::Command;
use voice_models::{Cancel, Error, Kind, Progress, Status};

use super::access;
use super::link::Link;
use crate::ids::VoiceModelId;
use crate::live::{
    VoiceError, VoiceErrorCode, VoiceModelInfo, VoiceModelProgress, VoiceModelState, VoiceModels,
};

const PROGRESS_EVERY: Duration = Duration::from_millis(150);
const BUSY_WAIT: Duration = Duration::from_millis(100);
const BUSY_TRIES: u32 = 50;

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Vad => "vad",
        Kind::Asr => "asr",
        Kind::Kws => "wake",
        Kind::Tts => "tts",
        Kind::Llm => "llm",
        Kind::Aux => "aux",
        Kind::Engine => "engine",
    }
}

fn state_of(link: &Link, id: &str) -> VoiceModelState {
    let installing = link
        .installs
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .contains_key(id);
    if installing {
        return VoiceModelState::Downloading;
    }
    match link.store.status(id) {
        Ok(Status::Ready) => VoiceModelState::Ready,
        Ok(Status::Corrupted) => VoiceModelState::Corrupt,
        Ok(Status::Partial(_) | Status::Missing) | Err(_) => VoiceModelState::Missing,
    }
}

pub fn required(link: &Link) -> Vec<String> {
    voice_engine::required(&link.engine_config(), &link.store)
}

pub fn list(link: &Link) -> VoiceModels {
    let needed = required(link);
    let hearing = voice_engine::hearing(&link.engine_config());
    let models = link
        .store
        .manifest()
        .models
        .iter()
        .filter_map(|model| {
            Some(VoiceModelInfo {
                id: VoiceModelId::of(&model.id)?,
                kind: kind_name(model.kind).to_owned(),
                language: model.language.clone(),
                size: model.unpacked_size,
                state: state_of(link, &model.id),
                license: model.license.clone(),
                needed: needed.contains(&model.id),
                listen: hearing.contains(&model.id.as_str()),
            })
        })
        .collect();
    VoiceModels { models }
}

pub fn publish(link: &Link) {
    link.slices.models.put(list(link));
    access::publish(link);
}

pub fn download(link: &Arc<Link>, id: &str) -> Result<(), RpcError> {
    let model = link
        .store
        .manifest()
        .get(id)
        .map_err(|error| RpcError::new(RpcError::BAD_ARGS, error.to_string()))?;
    let ids: Vec<String> = model
        .requires
        .iter()
        .cloned()
        .chain([id.to_owned()])
        .collect();
    let cancel = {
        let mut installs = link.installs.lock().unwrap_or_else(PoisonError::into_inner);
        if installs.contains_key(id) {
            return Ok(());
        }
        let cancel = Cancel::new();
        installs.insert(id.to_owned(), cancel.clone());
        cancel
    };
    publish(link);
    let link = link.clone();
    let id = id.to_owned();
    std::thread::Builder::new()
        .name("voice-models".into())
        .spawn(move || install(&link, &id, &ids, &cancel))
        .map_err(|error| RpcError::internal(error.to_string()))?;
    Ok(())
}

fn install(link: &Arc<Link>, id: &str, ids: &[String], cancel: &Cancel) {
    let (tx, rx) = channel::<Progress>();
    let reporter = {
        let link = link.clone();
        std::thread::Builder::new()
            .name("voice-progress".into())
            .spawn(move || {
                let mut last = Instant::now() - PROGRESS_EVERY;
                for progress in rx {
                    let done = progress.model_done >= progress.model_total;
                    if last.elapsed() < PROGRESS_EVERY && !done {
                        continue;
                    }
                    last = Instant::now();
                    link.slices.progress.set(
                        &progress.model,
                        VoiceModelProgress {
                            state: VoiceModelState::Downloading,
                            done: progress.model_done,
                            total: progress.model_total,
                        },
                    );
                }
            })
    };
    let result = link.store.install(id, cancel, Some(&tx));
    drop(tx);
    if let Ok(reporter) = reporter {
        let _ = reporter.join();
    }
    link.installs
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(id);
    for model in ids {
        link.slices.progress.remove(model);
    }
    publish(link);
    match result {
        Ok(()) => link.send(Command::Models),
        Err(Error::Cancelled) => {}
        Err(error) => {
            let code = match error {
                Error::Sha256Mismatch { .. } => VoiceErrorCode::ModelCorrupt,
                _ => VoiceErrorCode::Network,
            };
            tracing::warn!(model = id, code = code.as_str(), "model download failed");
            link.slices.state.change(|state| {
                state.error = Some(VoiceError {
                    code,
                    detail: Some(error.to_string()),
                });
            });
        }
    }
}

pub fn cancel(link: &Link, id: &str) {
    let installs = link.installs.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(cancel) = installs.get(id) {
        cancel.cancel();
    }
}

pub fn delete(link: &Link, id: &str) -> Result<(), RpcError> {
    link.store
        .manifest()
        .get(id)
        .map_err(|error| RpcError::new(RpcError::BAD_ARGS, error.to_string()))?;
    cancel(link, id);
    let mut tries = 0;
    let result = loop {
        match link.store.delete(id) {
            Err(Error::Busy(_)) if tries < BUSY_TRIES => {
                tries += 1;
                std::thread::sleep(BUSY_WAIT);
            }
            other => break other,
        }
    };
    link.send(Command::Models);
    publish(link);
    result.map_err(|error| RpcError::internal(error.to_string()))
}
