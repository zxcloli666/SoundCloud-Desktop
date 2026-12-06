use std::path::PathBuf;
use std::sync::Arc;

use sc_app::{Builder, Change, Slice};
use sc_i18n::Lang;
use sc_model::Track;
use sc_model::display::{artist_display, display_title};
use sc_player::{Player, PlayerClock, PlayerEvent};
use sc_settings::SettingsHandle;
use scd_settings::{DesktopSettings, DesktopSettingsHandle, OBS_PORT_MIN};
use tokio::sync::broadcast::{Receiver, error::RecvError};
use tokio::sync::watch;

use crate::input::{Clock, Input, Prefs, TrackInfo};
use crate::status::ObsStatus;

pub(crate) struct Sources {
    pub player: Player,
    pub settings: SettingsHandle,
    pub desktop: DesktopSettingsHandle,
}

pub(crate) struct Follower {
    sources: Sources,
    cached: Option<(Arc<Track>, TrackInfo)>,
}

impl Follower {
    pub(crate) fn new(sources: Sources) -> Self {
        Self {
            sources,
            cached: None,
        }
    }

    pub(crate) fn active(&self) -> bool {
        let prefs = self.sources.desktop.read(prefs_of);
        prefs.server || prefs.txt.is_some()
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
            clock: self.clock(),
        }
    }

    fn clock(&self) -> Clock {
        let live = self.sources.player.clock();
        Clock {
            pos_ms: live.pos * 1000.0,
            at_ms: live.at,
            rate: live.rate,
            running: live.playing,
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
    let mut active = follower.active();
    let mut events = active.then(|| follower.sources.player.subscribe());
    let mut clock = active.then(|| follower.sources.player.watch_clock());
    app.runtime().spawn(async move {
        loop {
            let event_recv = async {
                match events.as_mut() {
                    Some(rx) => rx.recv().await,
                    None => std::future::pending().await,
                }
            };
            let clock_recv = async {
                match clock.as_mut() {
                    Some(rx) => rx.changed().await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                change = bus.recv() => match change {
                    Ok(Change::Slice(changed)) => {
                        let key = &*changed.key;
                        if key == scd_settings::SLICE_KEY || key == sc_settings::SLICE_KEY {
                            let next_active = follower.active();
                            let was_active = active;
                            active = next_active;
                            sync_player(&follower, active, &mut events, &mut clock);
                            if !was_active && !active && key != scd_settings::SLICE_KEY {
                                continue;
                            }
                        } else if !(active && key == sc_player::NOW_KEY) {
                            continue;
                        }
                    }
                    Ok(_) => continue,
                    Err(RecvError::Lagged(_)) => {
                        let next_active = follower.active();
                        if !active && !next_active {
                            continue;
                        }
                        active = next_active;
                        sync_player(&follower, active, &mut events, &mut clock);
                    }
                    Err(RecvError::Closed) => return,
                },
                event = event_recv => match event {
                    Ok(
                        PlayerEvent::Track(_)
                        | PlayerEvent::Playing(_)
                        | PlayerEvent::Seek(_)
                        | PlayerEvent::Align(_)
                        | PlayerEvent::Replay
                        | PlayerEvent::Speed { .. }
                        | PlayerEvent::Clear
                        | PlayerEvent::Ended(_),
                    )
                    | Err(RecvError::Lagged(_)) => {}
                    Ok(_) => continue,
                    Err(RecvError::Closed) => return,
                },
                changed = clock_recv => {
                    if changed.is_err() {
                        return;
                    }
                    if let Some(rx) = clock.as_mut() {
                        let _ = rx.borrow_and_update();
                    }
                }
                changed = status.changed() => {
                    if changed.is_err() {
                        return;
                    }
                    slice.set_if_changed(status.borrow_and_update().clone());
                    continue;
                }
            }
            input.send_replace(follower.input());
        }
    });
}

fn sync_player(
    follower: &Follower,
    active: bool,
    events: &mut Option<Receiver<PlayerEvent>>,
    clock: &mut Option<watch::Receiver<PlayerClock>>,
) {
    if active {
        if events.is_none() {
            *events = Some(follower.sources.player.subscribe());
        }
        if clock.is_none() {
            *clock = Some(follower.sources.player.watch_clock());
        }
    } else {
        *events = None;
        *clock = None;
    }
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
    let local = sc_local::is_local_urn(&track.urn);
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
