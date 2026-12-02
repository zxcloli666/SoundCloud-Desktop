use sc_player::SavedQueue;
use serde_json::Value;

use super::view::View;

pub trait Port: Send + Sync {
    fn view(&self) -> View;
    fn saved(&self) -> Option<SavedQueue>;
    fn restore(&self, saved: SavedQueue, playing: bool);
    fn has(&self, method: &str) -> bool;
    fn call(&self, method: &str, args: Value) -> Result<Value, String>;
    fn enqueue(&self, key: Value) -> bool;
}

pub fn invoke(port: &dyn Port, method: &str, args: Value) -> Result<Value, String> {
    if !port.has(method) {
        return Err(format!("no method {method}"));
    }
    port.call(method, args)
}
