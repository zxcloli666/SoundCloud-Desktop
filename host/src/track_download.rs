use std::collections::HashSet;
use std::sync::{Mutex, OnceLock, PoisonError};

use sc_app::{App, Store};
use sc_cache::{Cache, Priority};
use sc_library::Library;
use scd_settings::DesktopSettingsHandle;

use crate::track_ask::track_ask;
use crate::ui_selection::read_track_entity;

fn offline_intents() -> &'static Mutex<HashSet<String>> {
    static INTENTS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    INTENTS.get_or_init(|| Mutex::new(HashSet::new()))
}

pub fn mark_offline_download_intent(urn: &str) {
    offline_intents()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(urn.to_owned());
}

pub fn is_offline_download_intent(urn: &str) -> bool {
    offline_intents()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .contains(urn)
}

pub fn clear_offline_download_intent(urn: &str) {
    offline_intents()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(urn);
}

#[derive(Clone)]
pub(crate) struct TrackDownloader {
    desktop: DesktopSettingsHandle,
    cache: Cache,
    store: Store,
}

impl TrackDownloader {
    pub(crate) fn new(desktop: DesktopSettingsHandle, cache: Cache, store: Store) -> Self {
        Self {
            desktop,
            cache,
            store,
        }
    }

    pub(crate) fn from_app(app: &App) -> Self {
        Self::new(
            app.state::<DesktopSettingsHandle>().clone(),
            app.state::<Cache>().clone(),
            app.store().clone(),
        )
    }

    fn auto_likes_enabled(&self) -> bool {
        self.desktop.read(|settings| settings.auto_download_likes)
    }

    pub(crate) fn is_saved(&self, urn: &str) -> bool {
        self.cache.is_pinned(urn)
    }

    async fn start(&self, urn: &str, priority: Priority) -> bool {
        if urn.starts_with("local:track:") {
            return false;
        }
        if self.cache.is_pinned(urn) {
            return true;
        }
        let Some(track) = read_track_entity(&self.store, &self.cache, urn) else {
            return false;
        };
        let ask = track_ask(&track);
        let request = self.cache.request_for(urn, &ask, priority, true);
        self.cache.offline_remember_tracks(vec![track]);
        self.cache.save_offline(request, false).await.is_ok()
    }

    pub(crate) async fn save(&self, urn: &str) -> bool {
        let track_download = !urn.starts_with("local:track:")
            && !self.cache.is_pinned(urn)
            && !self.cache.is_cached(urn);
        if track_download {
            mark_offline_download_intent(urn);
        }
        let ok = self.start(urn, Priority::Playback).await;
        if !ok && track_download {
            clear_offline_download_intent(urn);
        }
        ok
    }

    pub(crate) async fn remove(&self, urn: &str) -> bool {
        let cache = self.cache.clone();
        let urn = urn.to_owned();
        tokio::task::spawn_blocking(move || cache.remove_cached(&urn))
            .await
            .unwrap_or(false)
    }

    pub(crate) async fn toggle(&self, urn: &str) -> bool {
        if self.is_saved(urn) {
            self.remove(urn).await;
            return false;
        }
        self.save(urn).await
    }

    pub(crate) fn after_like(&self, urn: &str, liked: bool) {
        if !liked || self.cache.is_pinned(urn) || !self.auto_likes_enabled() {
            return;
        }
        let this = self.clone();
        let urn = urn.to_owned();
        tokio::spawn(async move {
            let _ = this.start(&urn, Priority::Background).await;
        });
    }

    pub(crate) async fn like(&self, library: &Library, urn: &str, on: bool) -> bool {
        let ok = library.like(urn, on).await;
        if ok {
            self.after_like(urn, on);
        }
        ok
    }

    pub(crate) async fn superlike(&self, library: &Library, urn: &str, on: bool) -> bool {
        let ok = library.superlike(urn, on).await;
        if ok {
            self.after_like(urn, on);
        }
        ok
    }
}

pub(crate) async fn like_track(app: &App, urn: &str, on: bool) -> bool {
    let library = app.state::<Library>();
    TrackDownloader::from_app(app).like(library, urn, on).await
}

pub(crate) async fn superlike_track(app: &App, urn: &str, on: bool) -> bool {
    let library = app.state::<Library>();
    TrackDownloader::from_app(app)
        .superlike(library, urn, on)
        .await
}
