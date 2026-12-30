use std::pin::Pin;

use sc_app::Store;
use sc_model::Track;
use sc_player::TrackStart;
use tokio::time::{Instant, Sleep};

use super::feed::playback_of;
use super::{Session, SessionDeps};
use crate::cover::file_cover_url;
use crate::metadata::{deck_duration_of, metadata_of};
use crate::types::TrackMetadata;

impl Session {
    fn meta(&mut self, store: &Store, track: &Track) -> TrackMetadata {
        let mut meta = metadata_of(track, deck_duration_of(store, &track.urn));
        if meta.cover_url.is_none()
            && let Some(covers) = &self.local_covers
            && let Some(path) = covers(&track.urn)
        {
            meta.cover_url = file_cover_url(&path);
        } else if let Some(raw_url) = meta.cover_url.clone()
            && raw_url.starts_with("https://")
            && let Some(remote) = self.remote_covers.clone()
        {
            if let Some(cached) = remote.cached_url(&raw_url) {
                meta.cover_url = Some(cached);
                self.pending_cover_url = None;
            } else {
                let replace_https = remote.replace_https();
                if self.pending_cover_url.as_deref() != Some(raw_url.as_str()) {
                    self.pending_cover_url = Some(raw_url.clone());
                    let tx = self.cover_tx.clone();
                    tokio::spawn(async move {
                        if let Some(file_url) = remote.fetch_and_cache(&raw_url).await {
                            let _ = tx.send((raw_url, file_url));
                        }
                    });
                }
                if replace_https {
                    meta.cover_url = None;
                }
            }
        }
        meta
    }

    pub(super) fn on_cover_ready(
        &mut self,
        deps: &SessionDeps,
        source_url: &str,
        file_url: String,
    ) {
        if self.pending_cover_url.as_deref() == Some(source_url) {
            self.pending_cover_url = None;
        }
        let Some(track) = deps.player.current() else {
            return;
        };
        let expected = crate::metadata::cover_url_of(&track);
        if expected.as_deref() != Some(source_url) {
            return;
        }
        let mut meta = metadata_of(&track, deck_duration_of(&deps.store, &track.urn));
        meta.cover_url = Some(file_url);
        if self.last_metadata.as_ref() != Some(&meta) {
            self.driver.set_metadata(&meta);
            self.last_metadata = Some(meta);
        }
    }

    pub(super) fn sync_initial(
        &mut self,
        deps: &SessionDeps,
        timer_armed: &mut bool,
        sync_sleep: Pin<&mut Sleep>,
    ) {
        if deps.player.current().is_some() {
            self.sync_full(deps, timer_armed, sync_sleep);
        }
    }

    pub(super) fn sync_full(
        &mut self,
        deps: &SessionDeps,
        timer_armed: &mut bool,
        sync_sleep: Pin<&mut Sleep>,
    ) {
        let Some(track) = deps.player.current() else {
            self.clear_if_needed(timer_armed);
            return;
        };
        let now = deps.player.now();
        let meta = self.meta(&deps.store, &track);
        let playback = playback_of(now.playing, deps.player.position());
        if self.last_metadata.as_ref() != Some(&meta) {
            self.driver.set_metadata(&meta);
            self.last_metadata = Some(meta);
        }
        self.driver.set_playback(playback);
        self.last_play_seq = Some(now.play_seq);
        self.last_playing = Some(now.playing);
        self.update_timer(now.playing, timer_armed, sync_sleep);
    }

    pub(super) fn on_track(
        &mut self,
        deps: &SessionDeps,
        start: &TrackStart,
        timer_armed: &mut bool,
        sync_sleep: Pin<&mut Sleep>,
    ) {
        if deps.player.now().play_seq > start.play_seq {
            return;
        }
        let meta = self.meta(&deps.store, &start.track);
        let meta_changed = self.last_metadata.as_ref() != Some(&meta);
        let seq_changed = self.last_play_seq != Some(start.play_seq);
        let playing_changed = self.last_playing != Some(start.playing);
        if !meta_changed && !seq_changed && !playing_changed {
            return;
        }
        if meta_changed {
            self.driver.set_metadata(&meta);
            self.last_metadata = Some(meta);
        }
        self.driver
            .set_playback(playback_of(start.playing, start.start));
        self.last_play_seq = Some(start.play_seq);
        self.last_playing = Some(start.playing);
        self.update_timer(start.playing, timer_armed, sync_sleep);
    }

    pub(super) fn on_playing(
        &mut self,
        deps: &SessionDeps,
        playing: bool,
        timer_armed: &mut bool,
        sync_sleep: Pin<&mut Sleep>,
    ) {
        let Some(track) = deps.player.current() else {
            self.clear_if_needed(timer_armed);
            return;
        };
        let meta = self.meta(&deps.store, &track);
        if self.last_metadata.as_ref() != Some(&meta) {
            self.driver.set_metadata(&meta);
            self.last_metadata = Some(meta);
        }
        self.driver
            .set_playback(playback_of(playing, deps.player.position()));
        self.last_playing = Some(playing);
        self.update_timer(playing, timer_armed, sync_sleep);
    }

    pub(super) fn on_seek(
        &mut self,
        deps: &SessionDeps,
        pos: f64,
        timer_armed: &mut bool,
        sync_sleep: Pin<&mut Sleep>,
    ) {
        if deps.player.current().is_none() {
            return;
        }
        let playing = deps.player.now().playing;
        self.driver.set_playback(playback_of(playing, pos));
        self.last_playing = Some(playing);
        self.update_timer(playing, timer_armed, sync_sleep);
    }

    pub(super) fn on_ended(&mut self, deps: &SessionDeps, timer_armed: &mut bool) {
        if deps.player.now().playing {
            return;
        }
        *timer_armed = false;
        if deps.player.current().is_none() {
            self.clear_if_needed(timer_armed);
            return;
        }
        self.driver
            .set_playback(playback_of(false, deps.player.position()));
        self.last_playing = Some(false);
    }

    pub(super) fn on_slice(
        &mut self,
        deps: &SessionDeps,
        timer_armed: &mut bool,
        sync_sleep: Pin<&mut Sleep>,
    ) {
        let Some(track) = deps.player.current() else {
            self.clear_if_needed(timer_armed);
            return;
        };
        let meta = self.meta(&deps.store, &track);
        if self.last_metadata.as_ref() == Some(&meta) {
            return;
        }
        let now = deps.player.now();
        self.driver.set_metadata(&meta);
        self.driver
            .set_playback(playback_of(now.playing, deps.player.position()));
        self.last_metadata = Some(meta);
        self.last_play_seq = Some(now.play_seq);
        self.last_playing = Some(now.playing);
        self.update_timer(now.playing, timer_armed, sync_sleep);
    }

    pub(super) fn on_position_tick(
        &mut self,
        deps: &SessionDeps,
        timer_armed: &mut bool,
        sync_sleep: Pin<&mut Sleep>,
    ) {
        let now = deps.player.now();
        if !now.playing || deps.player.current().is_none() {
            *timer_armed = false;
            return;
        }
        self.driver
            .set_playback(playback_of(true, deps.player.position()));
        sync_sleep.reset(Instant::now() + self.sync_interval);
    }

    pub(super) fn clear_if_needed(&mut self, timer_armed: &mut bool) {
        *timer_armed = false;
        if self.last_metadata.is_some() || self.last_playing.is_some() {
            self.driver.clear();
            self.last_metadata = None;
            self.last_play_seq = None;
            self.last_playing = None;
        }
    }

    fn update_timer(&self, playing: bool, timer_armed: &mut bool, sync_sleep: Pin<&mut Sleep>) {
        if self.periodic_sync && playing {
            sync_sleep.reset(Instant::now() + self.sync_interval);
            *timer_armed = true;
        } else {
            *timer_armed = false;
        }
    }
}
