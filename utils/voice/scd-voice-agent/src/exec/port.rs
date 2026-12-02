use sc_player::SavedQueue;
use serde_json::Value;

use super::view::View;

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
}

pub fn invoke(port: &dyn Port, method: &str, args: Value) -> Result<Value, String> {
    if !port.has(method) {
        return Err(format!("no method {method}"));
    }
    port.call(method, args)
}
