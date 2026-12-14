use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

use scd_hotkeys::HotkeysHandle;
use voice_audio::DeviceList;
use voice_engine::{Command, Config, Engine};
use voice_models::{Cancel, Store};
use voice_resolve::Library;

use super::catalog::ApiCatalog;
use super::devices::WatchState;
use super::follow::Applied;
use super::setup::{Commands, Permission};
use super::slices::Slices;
use super::wake_confirm::WakeConfirm;
use crate::chat::{ChatSession, DirectLlm};
use crate::exec::Executor;
use crate::handle::VoiceHandle;
use crate::hw::cached_hardware;
use crate::island::Island;
use crate::live::VoiceLlmStatus;
use crate::types::VoiceConfig;

pub struct Link {
    pub engine: Engine,
    pub store: Arc<Store>,
    pub slices: Slices,
    pub voice: VoiceHandle,
    pub library: Arc<RwLock<Library>>,
    pub catalog: ApiCatalog,
    pub permission: Arc<dyn Permission>,
    pub hotkeys: HotkeysHandle,
    pub listing: fn() -> DeviceList,
    pub commands: Option<Commands>,
    pub island: Island,
    pub exec: Mutex<Option<Executor>>,
    pub chat: Arc<Mutex<Option<Arc<ChatSession>>>>,
    pub direct: Arc<DirectLlm>,
    pub app_store: sc_app::Store,
    pub applied: Mutex<Applied>,
    pub star: Arc<AtomicBool>,
    pub meter: AtomicBool,
    pub drawing: Arc<AtomicBool>,
    pub drawing_task: Mutex<Option<tokio::task::AbortHandle>>,
    pub devices: Mutex<Option<DeviceList>>,
    pub watching: Mutex<WatchState>,
    pub previewing: Mutex<Option<String>>,
    pub installs: Mutex<HashMap<String, Cancel>>,
    pub wake_confirm: WakeConfirm,
}

impl Link {
    pub fn send(&self, command: Command) {
        self.engine.send(command);
    }

    pub fn config(&self) -> VoiceConfig {
        self.voice.config()
    }

    pub fn engine_config(&self) -> Config {
        let value = serde_json::to_value(self.config()).unwrap_or_default();
        let mut config: Config = serde_json::from_value(value).unwrap_or_default();
        config.names = crate::voices::voice_names(&config.speak.voice);
        config
    }

    pub fn starred(&self) -> bool {
        self.star.load(Ordering::Relaxed)
    }

    pub fn active(&self) -> bool {
        self.starred() && self.config().enabled
    }

    pub fn is_drawing(&self) -> bool {
        self.drawing.load(Ordering::Relaxed)
    }

    pub fn chat_session(&self) -> Option<Arc<ChatSession>> {
        self.chat
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn cancel_chat(&self) {
        if let Some(chat) = self.chat_session() {
            chat.cancel_all();
        }
    }

    pub fn publish_llm_status(&self) {
        let llama = self.direct.llama().snapshot();
        self.slices.llm_status.put(VoiceLlmStatus {
            has_api_key: self.direct.has_api_key(),
            llama_running: llama.running,
            llama_model: llama.model,
            llama_engine_available: llama.engine_available,
            hardware: cached_hardware().cloned().unwrap_or_default(),
        });
    }
}
