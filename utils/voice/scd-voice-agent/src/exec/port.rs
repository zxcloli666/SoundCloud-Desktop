use std::time::Duration;

use sc_player::SavedQueue;
use serde::Serialize;
use serde_json::Value;
use voice_engine::EntityEvent;

use super::view::{Playing, View};
use crate::ui_port::{UiPortError, VoiceUiAnswer, VoiceUiAsk};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Listed {
    pub n: usize,
    pub title: String,
    pub artist: String,
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LatestNews {
    pub id: String,
    pub title: String,
    pub text: String,
    pub published_at: u64,
    pub unread: u32,
}

pub trait Port: Send + Sync {
    fn view(&self) -> View;
    fn saved(&self) -> Option<SavedQueue>;
    fn restore(&self, saved: SavedQueue, playing: bool);
    fn has(&self, method: &str) -> bool;
    fn call(&self, method: &str, args: Value) -> Result<Value, String>;
    fn enqueue(&self, key: Value) -> bool;
    fn open_news(&self) -> bool {
        false
    }

    fn latest_news(&self) -> Option<LatestNews> {
        None
    }

    fn slice(&self, _key: &str) -> Option<Value> {
        None
    }

    fn wait_slice(
        &self,
        key: &str,
        ready: &(dyn Fn(&Value) -> bool + Send + Sync),
    ) -> Option<Value> {
        self.slice(key).filter(ready)
    }

    fn wait_slice_timeout(
        &self,
        key: &str,
        _timeout: Duration,
        ready: &(dyn Fn(&Value) -> bool + Send + Sync),
    ) -> Option<Value> {
        self.wait_slice(key, ready)
    }

    fn resolve(&self, _query: &str, _kinds: &[String]) -> Result<Vec<EntityEvent>, String> {
        Ok(Vec::new())
    }

    fn up_next(&self, limit: usize) -> Vec<Playing> {
        self.view().up_next.into_iter().take(limit).collect()
    }

    fn owned_tracks(&self, _list: &str) -> Option<Vec<Listed>> {
        None
    }

    fn ui_ask(&self, _ask: VoiceUiAsk) -> Result<VoiceUiAnswer, UiPortError> {
        Err(UiPortError::Unavailable)
    }
}

pub fn invoke(port: &dyn Port, method: &str, args: Value) -> Result<Value, String> {
    if !port.has(method) {
        return Err(format!("no method {method}"));
    }
    port.call(method, args)
}
