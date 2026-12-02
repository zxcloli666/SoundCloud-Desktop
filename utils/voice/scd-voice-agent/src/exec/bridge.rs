use sc_app::App;
use sc_library::Library;
use sc_player::{Player, RepeatMode, SavedQueue};
use sc_settings::{Language, SettingsHandle};
use serde_json::Value;
use tokio::runtime::Handle;

use super::port::Port;
use super::view::{Playing, Repeat, View};

const UP_NEXT_LIMIT: usize = 5;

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

fn lang_code(language: Language) -> &'static str {
    match language {
        Language::En => "en",
        Language::Ru => "ru",
        Language::Tr => "tr",
        Language::Ko => "ko",
        Language::Pt => "pt",
        Language::Es => "es",
        Language::Fr => "fr",
    }
}

fn brief(track: &sc_model::Track) -> Playing {
    Playing {
        urn: track.urn.clone(),
        title: track.title.clone(),
        artist: track.user.username.clone(),
        duration: track.duration as f64 / 1000.0,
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
        let tracks = player.tracks();
        let start = queue.index.map_or(0, |index| index + 1);
        let up_next = tracks
            .iter()
            .skip(start)
            .take(UP_NEXT_LIMIT)
            .map(|track| brief(track))
            .collect();
        let app_language = lang_code(self.app.state::<SettingsHandle>().read(|s| s.language));
        View {
            track: current.as_deref().map(brief),
            queue: queue.tracks,
            up_next,
            position: player.position(),
            playing: now.playing,
            volume: now.volume,
            muted_volume: now.muted_volume,
            rate: now.rate,
            shuffle: queue.shuffle,
            repeat: repeat(queue.repeat),
            liked,
            app_language: app_language.to_owned(),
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
