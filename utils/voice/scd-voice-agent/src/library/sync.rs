use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use sc_app::{App, Change};
use sc_model::{Track, User};
use tokio::sync::broadcast::error::RecvError;
use tokio::time::{Instant, timeout_at};
use voice_resolve::Library;

use super::artists::liked_artists;
use super::ask::{Answer, read_names};
use super::names::{Heard, library_names, spoken_names, with_asked};
use super::owned::{OwnedTrack, entities, owned_tracks, with_readings};
use crate::handle::VoiceHandle;
use crate::patch::{VoiceBoostsPatch, VoicePatch};
use crate::register::CONFIG_KEY;
use crate::types::VoiceLanguage;

pub const OWNED_KEY: &str = "library.owned";
pub const AUTH_KEY: &str = "auth.session";

pub type Later<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

#[derive(Debug, Clone, Default)]
pub struct Lists {
    pub liked: Vec<Track>,
    pub superliked: Vec<Track>,
    pub followed: Vec<User>,
}

pub trait Source: Send + Sync + 'static {
    fn lists(&self) -> Later<'_, Option<Lists>>;
    fn ask(&self, language: VoiceLanguage, names: Vec<String>) -> Later<'_, Option<Answer>>;
}

struct Follower {
    voice: VoiceHandle,
    library: Arc<RwLock<Library>>,
    source: Arc<dyn Source>,
}

fn epoch_of(app: &App) -> u64 {
    app.snapshot(&[OWNED_KEY.to_owned()])
        .slices
        .first()
        .and_then(|slice| slice.value["epoch"].as_u64())
        .unwrap_or_default()
}

fn signed_in(app: &App) -> bool {
    app.snapshot(&[AUTH_KEY.to_owned()])
        .slices
        .first()
        .is_some_and(|slice| slice.value["logged_in"] == true)
}

fn watched(key: &str) -> bool {
    key == CONFIG_KEY || key == OWNED_KEY || key == AUTH_KEY
}

impl Follower {
    fn publish(&self, tracks: &[OwnedTrack]) {
        *self.library.write().unwrap_or_else(PoisonError::into_inner) =
            Library::new(entities(tracks));
    }

    fn boost(&self, artists: Option<Vec<String>>, spoken: Option<Vec<String>>) {
        let boosts = self.voice.config().boosts;
        let artists = artists.filter(|names| *names != boosts.artists);
        let spoken = spoken.filter(|names| *names != boosts.spoken);
        if artists.is_none() && spoken.is_none() {
            return;
        }
        let patch = VoicePatch {
            boosts: Some(VoiceBoostsPatch { artists, spoken }),
            ..VoicePatch::default()
        };
        if let Err(error) = self.voice.patch(patch) {
            tracing::warn!(%error, "voice boosts not saved");
        }
    }

    async fn read(&self) {
        let Some(lists) = self.source.lists().await else {
            return;
        };
        let language = self.voice.config().language;
        let learned = || match language {
            VoiceLanguage::Ru => self.voice.readings(),
            VoiceLanguage::En => Vec::new(),
        };
        let owned = owned_tracks(&[&lists.superliked, &lists.liked]);
        self.publish(&with_readings(
            &owned,
            &with_asked(&Heard::new(), &learned()),
        ));
        let all: Vec<Track> = lists
            .superliked
            .iter()
            .chain(&lists.liked)
            .cloned()
            .collect();
        let artists = liked_artists(&all, &lists.followed);
        self.boost(Some(artists.clone()), None);
        let names = library_names(language, &artists, &owned);
        let source = self.source.clone();
        let heard = read_names(&names, move |part| {
            let source = source.clone();
            async move { source.ask(language, part).await }
        })
        .await;
        let asked = learned();
        let known = with_asked(&heard, &asked);
        self.publish(&with_readings(&owned, &known));
        let favourite = owned_tracks(&[&lists.superliked]);
        let spoken = spoken_names(language, &asked, &artists, &favourite, &known);
        self.boost(None, Some(spoken));
    }
}

pub fn follow(
    app: App,
    voice: VoiceHandle,
    library: Arc<RwLock<Library>>,
    source: Arc<dyn Source>,
    settle: Duration,
) {
    let follower = Follower {
        voice,
        library,
        source,
    };
    let mut bus = app.store().bus().subscribe();
    let rt = app.runtime().clone();
    rt.spawn(async move {
        let mut read: Option<u64> = None;
        let mut due: Option<Instant> = None;
        loop {
            let ready = follower.voice.config().enabled && signed_in(&app);
            let epoch = epoch_of(&app);
            if !ready {
                read = None;
                due = None;
            } else if read.is_none() {
                read = Some(epoch);
                follower.read().await;
            } else if read != Some(epoch) {
                let at = *due.get_or_insert_with(|| Instant::now() + settle);
                if Instant::now() >= at {
                    due = None;
                    read = Some(epoch);
                    follower.read().await;
                }
            } else {
                due = None;
            }
            let wait = due.unwrap_or_else(|| Instant::now() + Duration::from_secs(86_400));
            match timeout_at(wait, bus.recv()).await {
                Ok(Ok(Change::Slice(slice))) if !watched(&slice.key) => {}
                Ok(Ok(_)) | Err(_) | Ok(Err(RecvError::Lagged(_))) => {}
                Ok(Err(RecvError::Closed)) => return,
            }
        }
    });
}
