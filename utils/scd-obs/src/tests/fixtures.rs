use std::sync::{Arc, Mutex, PoisonError};

use bytes::Bytes;
use futures_util::future::BoxFuture;
use sc_i18n::Lang;
use scd_settings::ObsTheme;
use tokio::sync::watch;

use crate::cover::{Cover, Covers};
use crate::input::{Clock, Input, Prefs, TrackInfo};
use crate::runner::Core;
use crate::server::Shared;
use crate::status::ObsStatus;

pub(super) const AT_MS: u64 = 1_800_000_000_000;
pub(super) const ARTWORK: &str = "https://i1.sndcdn.com/artworks-x-t500x500.jpg";

pub(super) fn prefs() -> Prefs {
    Prefs {
        server: false,
        port: 0,
        txt: None,
        template: "{artist} - {title}".to_owned(),
        theme: ObsTheme::Card,
        progress: true,
        hide_paused: false,
        accent: "#ff5500".to_owned(),
    }
}

pub(super) fn track() -> TrackInfo {
    TrackInfo {
        title: "Midnight City".to_owned(),
        artist: "M83".to_owned(),
        url: Some("https://soundcloud.com/m83/midnight-city".to_owned()),
        artwork: Some(ARTWORK.to_owned()),
        duration_ms: 243_000,
    }
}

pub(super) fn input() -> Input {
    Input {
        prefs: prefs(),
        lang: Lang::En,
        track: Some(track()),
        playing: true,
        clock: Clock {
            pos_ms: 12_000.0,
            at_ms: AT_MS,
            rate: 1.0,
            running: true,
        },
    }
}

pub(super) fn serving() -> Input {
    let mut serving = input();
    serving.prefs.server = true;
    serving
}

#[derive(Default)]
pub(super) struct Shelf {
    asked: Mutex<Vec<String>>,
}

impl Shelf {
    pub(super) fn asked(&self) -> Vec<String> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Covers for Shelf {
    fn fetch(&self, url: &str) -> BoxFuture<'static, Option<Cover>> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(url.to_owned());
        let found = (!url.contains("broken")).then(|| Cover {
            content_type: "image/jpeg".to_owned(),
            data: Bytes::from(url.to_owned()),
        });
        Box::pin(async move { found })
    }
}

pub(super) struct Rig {
    pub core: Core,
    pub shared: Shared,
    pub shelf: Arc<Shelf>,
    pub status: watch::Receiver<ObsStatus>,
}

impl Rig {
    pub(super) fn new(first: &Input) -> Self {
        let shelf = Arc::new(Shelf::default());
        let (status_tx, status) = watch::channel(ObsStatus::default());
        let (core, shared) = Core::new(first, shelf.clone(), status_tx);
        Self {
            core,
            shared,
            shelf,
            status,
        }
    }

    pub(super) async fn apply(&mut self, input: &Input) -> ObsStatus {
        self.core.apply(input, &self.shared).await;
        self.status.borrow().clone()
    }
}
