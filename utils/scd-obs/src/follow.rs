use std::path::PathBuf;
use std::sync::Arc;

use sc_app::{Builder, Change, Slice, Store};
use sc_i18n::Lang;
use sc_model::Track;
use sc_model::display::{artist_display, display_title};
use sc_player::Player;
use sc_settings::SettingsHandle;
use scd_settings::{DesktopSettings, DesktopSettingsHandle, OBS_PORT_MIN};
use serde::Deserialize;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::watch;

use crate::input::{Clock, Input, Prefs, TrackInfo};
use crate::status::ObsStatus;
use crate::view::now_ms;

const LOCAL_PREFIX: &str = "local:";

pub(crate) struct Sources {
    pub player: Player,
    pub settings: SettingsHandle,
    pub desktop: DesktopSettingsHandle,
    pub store: Store,
}

pub(crate) struct Follower {
    sources: Sources,
    cached: Option<(Arc<Track>, TrackInfo)>,
}

#[derive(Deserialize)]
struct ClockSlice {
    pos: f64,
    at: u64,
    rate: f64,
    playing: bool,
}

impl Follower {
    pub(crate) fn new(sources: Sources) -> Self {
        Self {
            sources,
            cached: None,
        }
    }

    pub(crate) fn input(&mut self) -> Input {
        let player = &self.sources.player;
        let now = player.now();
        let current = player.current();
        Input {
            prefs: self.sources.desktop.read(prefs_of),
            lang: Lang::parse(
                self.sources
                    .settings
                    .read(|settings| settings.language)
                    .code(),
            ),
            track: current.map(|track| self.track_info(track)),
            playing: now.playing,
            clock: self.clock(now.rate),
        }
    }

    fn clock(&self, rate: f64) -> Clock {
        let slice = self
            .sources
            .store
            .get(sc_player::CLOCK_KEY)
            .and_then(|message| {
                serde_json::from_value::<ClockSlice>((*message.value).clone()).ok()
            });
        match slice {
            Some(slice) => Clock {
                pos_ms: slice.pos * 1000.0,
                at_ms: slice.at,
                rate: slice.rate,
                running: slice.playing,
            },
            None => Clock {
                pos_ms: 0.0,
                at_ms: now_ms(),
                rate,
                running: false,
            },
        }
    }

    fn track_info(&mut self, track: Arc<Track>) -> TrackInfo {
        if let Some((known, info)) = &self.cached
            && Arc::ptr_eq(known, &track)
        {
            return info.clone();
        }
        let info = info_of(&track);
        self.cached = Some((track, info.clone()));
        info
    }
}

pub(crate) fn spawn(
    app: &Builder,
    mut follower: Follower,
    input: watch::Sender<Input>,
    mut status: watch::Receiver<ObsStatus>,
    slice: Slice<ObsStatus>,
) {
    let mut bus = app.store().bus().subscribe();
    app.runtime().spawn(async move {
        loop {
            tokio::select! {
                change = bus.recv() => match change {
                    Ok(Change::Slice(changed)) if is_relevant(&changed.key) => {}
                    Ok(_) => continue,
                    Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => return,
                },
                changed = status.changed() => {
                    if changed.is_err() {
                        return;
                    }
                    slice.set(status.borrow_and_update().clone());
                    continue;
                }
            }
            input.send_replace(follower.input());
        }
    });
}

fn is_relevant(key: &str) -> bool {
    key == sc_player::NOW_KEY
        || key == sc_player::CLOCK_KEY
        || key == scd_settings::SLICE_KEY
        || key == sc_settings::SLICE_KEY
}

pub(crate) fn prefs_of(settings: &DesktopSettings) -> Prefs {
    let enabled = settings.obs_enabled;
    let path = settings.obs_txt_path.trim();
    Prefs {
        server: enabled && settings.obs_server && settings.obs_port >= OBS_PORT_MIN,
        port: settings.obs_port,
        txt: (enabled && settings.obs_txt && !path.is_empty()).then(|| PathBuf::from(path)),
        template: settings.obs_template.clone(),
        theme: settings.obs_theme,
        progress: settings.obs_progress,
        hide_paused: settings.obs_hide_paused,
        accent: settings.accent_color.clone(),
    }
}

pub(crate) fn info_of(track: &Track) -> TrackInfo {
    let local = track.urn.starts_with(LOCAL_PREFIX);
    let primary = artist_display(track).primary;
    let artist = if primary.trim().is_empty() {
        track.user.username.clone()
    } else {
        primary
    };
    TrackInfo {
        title: display_title(track),
        artist,
        url: track
            .permalink_url
            .as_deref()
            .filter(|_| !local)
            .map(strip_query),
        artwork: if local { None } else { artwork_of(track) },
        duration_ms: track.duration,
    }
}

fn strip_query(url: &str) -> String {
    url.split('?').next().unwrap_or(url).to_owned()
}

fn artwork_of(track: &Track) -> Option<String> {
    let picked = track
        .artwork_url
        .as_deref()
        .filter(|url| !url.is_empty())
        .or(track.user.avatar_url.as_deref())?;
    picked
        .starts_with("http")
        .then(|| picked.replacen("-large", "-t500x500", 1))
}
