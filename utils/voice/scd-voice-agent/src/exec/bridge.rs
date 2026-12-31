use std::sync::Arc;
use std::time::Duration;

use sc_app::{App, Change, Event};
use sc_library::{Library, LibraryList};
use sc_player::{Player, RepeatMode, SavedQueue};
use sc_settings::{Language, SettingsHandle};
use serde_json::Value;
use tokio::runtime::Handle;
use tokio::time::Instant;
use voice_engine::{Engine, EntityEvent};

use super::port::{LatestNews, Listed, Port};
use super::slice_view::{
    effect_of, page_of, room_of, sleep_of, up_next_from_slices, view_from_slices,
};
use super::view::{Playing, Repeat, View};
use crate::host::ApiCatalog;
use crate::tools::read_latest_news;
use crate::ui_port::{UiPort, UiPortError, VoiceUiAnswer, VoiceUiAsk};

const UP_NEXT_LIMIT: usize = 5;
const SLICE_WAIT: Duration = Duration::from_secs(30);

#[derive(Clone)]
pub struct CatalogLink {
    pub catalog: ApiCatalog,
    pub engine: Option<Engine>,
    pub liked: Arc<dyn Fn() -> Vec<String> + Send + Sync>,
}

pub struct AppBridge {
    pub app: App,
    pub rt: Handle,
    player: Option<Player>,
    library: Option<Library>,
    catalog: Option<CatalogLink>,
    open_news: Option<Event<()>>,
}

impl AppBridge {
    pub fn from_app(app: App, catalog: Option<CatalogLink>, open_news: Option<Event<()>>) -> Self {
        let rt = app.runtime().clone();
        let player = Some(app.state::<Player>().clone());
        let library = Some(app.state::<Library>().clone());
        Self {
            app,
            rt,
            player,
            library,
            catalog,
            open_news,
        }
    }

    pub fn slices_only(
        app: App,
        catalog: Option<CatalogLink>,
        open_news: Option<Event<()>>,
    ) -> Self {
        let rt = app.runtime().clone();
        Self {
            app,
            rt,
            player: None,
            library: None,
            catalog,
            open_news,
        }
    }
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
        Language::Uk => "uk",
        Language::De => "de",
        Language::Ar => "ar",
        Language::Zh => "zh",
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

fn listed(tracks: &[sc_model::Track]) -> Vec<Listed> {
    tracks
        .iter()
        .enumerate()
        .map(|(at, track)| Listed {
            n: at + 1,
            title: track.title.clone(),
            artist: track.user.username.clone(),
            id: track.urn.clone(),
        })
        .collect()
}

impl Port for AppBridge {
    fn view(&self) -> View {
        let Some(player) = &self.player else {
            return view_from_slices(|key| self.slice(key));
        };
        let (now, queue) = (player.now(), player.queue());
        let current = player.current();
        let reaction = current
            .as_ref()
            .zip(self.library.as_ref())
            .map(|(track, library)| library.reaction(&track.urn))
            .unwrap_or_default();
        let liked = current
            .as_ref()
            .is_some_and(|track| track.user_favorite == Some(true))
            || reaction.liked;
        let up_next = self.up_next(UP_NEXT_LIMIT);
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
            disliked: reaction.disliked,
            superliked: reaction.superliked,
            sleep: sleep_of(self.slice("player.sleep").as_ref()),
            effect: effect_of(self.slice("sound.effects").as_ref()),
            room: room_of(self.slice("rooms.state").as_ref()),
            app_language: app_language.to_owned(),
            page: page_of(self.slice("ui.route").as_ref()),
        }
    }

    fn saved(&self) -> Option<SavedQueue> {
        self.player.as_ref().map(Player::peek_saved_queue)
    }

    fn restore(&self, saved: SavedQueue, playing: bool) {
        if let Some(player) = &self.player {
            player.restore_queue(saved, playing);
        }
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
        serde_json::from_value(key).is_ok_and(|key| {
            self.rt
                .block_on(self.app.dispatch_args("library.queue", LibraryList { key }))
                .is_ok_and(|queued| queued == Value::Bool(true))
        })
    }

    fn open_news(&self) -> bool {
        let Some(event) = self
            .open_news
            .as_ref()
            .filter(|_| self.app.has_method("news.refresh"))
        else {
            return false;
        };
        event.emit(&());
        true
    }

    fn latest_news(&self) -> Option<LatestNews> {
        read_latest_news(&self.app)
    }

    fn slice(&self, key: &str) -> Option<Value> {
        self.app
            .store()
            .get(key)
            .map(|slice| (*slice.value).clone())
    }

    fn wait_slice(
        &self,
        key: &str,
        ready: &(dyn Fn(&Value) -> bool + Send + Sync),
    ) -> Option<Value> {
        self.wait_slice_timeout(key, SLICE_WAIT, ready)
    }

    fn wait_slice_timeout(
        &self,
        key: &str,
        timeout: Duration,
        ready: &(dyn Fn(&Value) -> bool + Send + Sync),
    ) -> Option<Value> {
        if let Some(current) = self.slice(key)
            && ready(&current)
        {
            return Some(current);
        }
        let store = self.app.store().clone();
        self.rt.block_on(async move {
            let mut rx = store.bus().subscribe();
            if let Some(current) = store.get(key).map(|slice| (*slice.value).clone())
                && ready(&current)
            {
                return Some(current);
            }
            let deadline = Instant::now() + timeout;
            loop {
                let got = tokio::time::timeout_at(deadline, rx.recv()).await;
                match got {
                    Ok(Ok(Change::Slice(slice))) if slice.key.as_ref() == key => {
                        let value = (*slice.value).clone();
                        if ready(&value) {
                            return Some(value);
                        }
                    }
                    Ok(Ok(_)) => {}
                    Ok(Err(tokio::sync::broadcast::error::RecvError::Lagged(_))) => {
                        if let Some(current) = store.get(key).map(|slice| (*slice.value).clone())
                            && ready(&current)
                        {
                            return Some(current);
                        }
                    }
                    Ok(Err(_)) | Err(_) => return None,
                }
            }
        })
    }

    fn resolve(&self, query: &str, kinds: &[String]) -> Result<Vec<EntityEvent>, String> {
        let Some(link) = &self.catalog else {
            return Ok(Vec::new());
        };
        let liked = (link.liked)();
        match &link.engine {
            Some(engine) => self
                .rt
                .block_on(link.catalog.search(engine, query, kinds, &liked)),
            None => self
                .rt
                .block_on(link.catalog.search_direct(query, kinds, &liked)),
        }
    }

    fn up_next(&self, limit: usize) -> Vec<Playing> {
        let Some(player) = &self.player else {
            return up_next_from_slices(|key| self.slice(key), limit);
        };
        let start = player.queue().index.map_or(0, |index| index + 1);
        player
            .tracks()
            .iter()
            .skip(start)
            .take(limit)
            .map(|t| brief(t))
            .collect()
    }

    fn owned_tracks(&self, list: &str) -> Option<Vec<Listed>> {
        let library = self.library.as_ref()?;
        match list {
            "likes" => self
                .rt
                .block_on(library.all_liked())
                .ok()
                .map(|l| listed(&l.tracks)),
            "superlikes" => self
                .rt
                .block_on(library.all_superlikes())
                .ok()
                .map(|t| listed(&t)),
            _ => None,
        }
    }

    fn ui_ask(&self, ask: VoiceUiAsk) -> Result<VoiceUiAnswer, UiPortError> {
        if !self.app.has_method("voice.ui_answer") {
            return Err(UiPortError::Unavailable);
        }
        self.app.state::<UiPort>().ask_blocking(&self.rt, ask)
    }
}
