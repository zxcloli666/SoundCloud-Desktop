use sc_app::App;
use sc_library::Library;
use sc_player::{Player, RepeatMode, SavedQueue};
use serde_json::Value;
use tokio::runtime::Handle;

use super::port::Port;
use super::view::{Playing, Repeat, View};

pub struct AppBridge {
    pub app: App,
    pub rt: Handle,
}

fn repeat(mode: RepeatMode) -> Repeat {
    match mode {
        RepeatMode::Off => Repeat::Off,
        RepeatMode::One => Repeat::One,
        RepeatMode::All => Repeat::All,
    }
}

impl Port for AppBridge {
    fn view(&self) -> View {
        let player = self.app.state::<Player>();
        let (now, queue) = (player.now(), player.queue());
        let current = player.current();
        let liked = current.as_ref().is_some_and(|track| {
            track.user_favorite == Some(true)
                || self.app.state::<Library>().reaction(&track.urn).liked
        });
        View {
            track: current.map(|track| Playing {
                urn: track.urn.clone(),
                title: track.title.clone(),
                artist: track.user.username.clone(),
            }),
            queue: queue.tracks,
            position: player.position(),
            playing: now.playing,
            volume: now.volume,
            muted_volume: now.muted_volume,
            shuffle: queue.shuffle,
            repeat: repeat(queue.repeat),
            liked,
        }
    }

    fn saved(&self) -> Option<SavedQueue> {
        Some(self.app.state::<Player>().peek_saved_queue())
    }

    fn restore(&self, saved: SavedQueue, playing: bool) {
        self.app.state::<Player>().restore_queue(saved, playing);
    }

    fn has(&self, method: &str) -> bool {
        self.app.has_method(method)
    }

    fn call(&self, method: &str, args: Value) -> Result<Value, String> {
        self.rt
            .block_on(self.app.dispatch(method, args))
            .map_err(|error| error.to_string())
    }

    fn enqueue(&self, key: Value) -> bool {
        self.call("library.queue", serde_json::json!({"key": key}))
            .is_ok_and(|queued| queued == Value::Bool(true))
    }
}
