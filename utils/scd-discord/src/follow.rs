use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::{Builder, Change, Slice};
use sc_i18n::Lang;
use sc_model::Track;
use sc_model::display::{artist_display, display_title};
use sc_player::{Player, PlayerClock, PlayerEvent};
use sc_settings::{Language, SettingsHandle};
use scd_settings::DesktopSettingsHandle;
use tokio::sync::broadcast::{Receiver, error::RecvError};
use tokio::sync::watch;

use crate::activity::Party;
use crate::input::{Input, Prefs, TrackInfo};
use crate::status::DiscordStatus;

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

    pub(crate) fn enabled(&self) -> bool {
        self.sources.desktop.read(|s| s.discord_rpc_enabled)
    }

    pub(crate) fn input(&mut self, lyric: Option<String>, party: Option<Party>) -> Input {
        let now = self.sources.player.now();
        let current = self.sources.player.current();
        let track = current.map(|track| self.track_info(track));
        Input {
            prefs: self.sources.desktop.read(prefs_of),
            lang: lang_of(self.sources.settings.read(|settings| settings.language)),
            track,
            playing: now.playing,
            rate: now.rate,
            pos: self.sources.player.position(),
            at_ms: unix_ms(),
            lyric,
            party,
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
    mut lyric: watch::Receiver<Option<String>>,
    mut party: watch::Receiver<Option<Party>>,
    mut status: watch::Receiver<DiscordStatus>,
    slice: Slice<DiscordStatus>,
) {
    let mut bus = app.store().bus().subscribe();
    let mut enabled = follower.enabled();
    let mut events = enabled.then(|| follower.sources.player.subscribe());
    let mut clock = enabled.then(|| follower.sources.player.watch_clock());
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
            let lyric_recv = async {
                if enabled {
                    lyric.changed().await
                } else {
                    std::future::pending().await
                }
            };
            let party_recv = async {
                if enabled {
                    party.changed().await
                } else {
                    std::future::pending().await
                }
            };
            tokio::select! {
                change = bus.recv() => match change {
                    Ok(Change::Slice(changed)) => {
                        let key = &*changed.key;
                        if key == scd_settings::SLICE_KEY || key == sc_settings::SLICE_KEY {
                            let next_enabled = follower.enabled();
                            if !enabled && !next_enabled {
                                continue;
                            }
                            enabled = next_enabled;
                            sync_player(&follower, enabled, &mut events, &mut clock);
                        } else if !(enabled && key == sc_player::NOW_KEY) {
                            continue;
                        }
                    }
                    Ok(_) => continue,
                    Err(RecvError::Lagged(_)) => {
                        let next_enabled = follower.enabled();
                        if !enabled && !next_enabled {
                            continue;
                        }
                        enabled = next_enabled;
                        sync_player(&follower, enabled, &mut events, &mut clock);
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
                changed = lyric_recv => {
                    if changed.is_err() {
                        return;
                    }
                }
                changed = party_recv => {
                    if changed.is_err() {
                        return;
                    }
                }
                changed = status.changed() => {
                    if changed.is_err() {
                        return;
                    }
                    slice.set_if_changed(*status.borrow_and_update());
                    continue;
                }
            }
            let line = lyric.borrow_and_update().clone();
            let room_party = party.borrow_and_update().clone();
            let next = follower.input(line, room_party);
            input.send_replace(next);
        }
    });
}

fn sync_player(
    follower: &Follower,
    enabled: bool,
    events: &mut Option<Receiver<PlayerEvent>>,
    clock: &mut Option<watch::Receiver<PlayerClock>>,
) {
    if enabled {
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

fn prefs_of(settings: &scd_settings::DesktopSettings) -> Prefs {
    Prefs {
        enabled: settings.discord_rpc_enabled,
        mode: settings.discord_rpc_mode,
        status: settings.discord_rpc_status,
        button: settings.discord_rpc_show_button,
        hide_paused: settings.discord_rpc_hide_paused,
        lyrics: settings.discord_rpc_lyrics,
    }
}

fn info_of(track: &Track) -> TrackInfo {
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
        artwork: track.artwork_url.clone().filter(|_| !local),
        url: track.permalink_url.clone().filter(|_| !local),
        duration_ms: track.duration,
    }
}

fn lang_of(language: Language) -> Lang {
    match language {
        Language::En => Lang::En,
        Language::Ru => Lang::Ru,
        Language::Tr => Lang::Tr,
        Language::Ko => Lang::Ko,
        Language::Pt => Lang::Pt,
        Language::Es => Lang::Es,
        Language::Fr => Lang::Fr,
        Language::Uk => Lang::Uk,
        Language::De => Lang::De,
        Language::Ar => Lang::Ar,
        Language::Zh => Lang::Zh,
    }
}

fn unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}
