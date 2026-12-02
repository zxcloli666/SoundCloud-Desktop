use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::{Builder, Change, Slice};
use sc_i18n::Lang;
use sc_model::Track;
use sc_model::display::{artist_display, display_title};
use sc_player::Player;
use sc_settings::{Language, SettingsHandle};
use scd_settings::DesktopSettingsHandle;
use tokio::sync::broadcast::error::RecvError;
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
    app.runtime().spawn(async move {
        loop {
            tokio::select! {
                change = bus.recv() => match change {
                    Ok(Change::Slice(changed)) if is_relevant(&changed.key) => {}
                    Ok(_) => continue,
                    Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => return,
                },
                changed = lyric.changed() => {
                    if changed.is_err() {
                        return;
                    }
                }
                changed = party.changed() => {
                    if changed.is_err() {
                        return;
                    }
                }
                changed = status.changed() => {
                    if changed.is_err() {
                        return;
                    }
                    slice.set(*status.borrow_and_update());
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

fn is_relevant(key: &str) -> bool {
    key == sc_player::NOW_KEY
        || key == sc_player::CLOCK_KEY
        || key == scd_settings::SLICE_KEY
        || key == sc_settings::SLICE_KEY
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
    }
}

fn unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}
