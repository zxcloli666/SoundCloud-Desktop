use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use sc_app::{Change, Store};
use sc_model::Track;
use sc_player::{DECK_KEY, NOW_KEY, Player, PlayerEvent, QUEUE_KEY, TrackStart};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::{broadcast, mpsc};
use tokio::time::{Instant, Sleep};

use crate::cover::{LocalCovers, file_cover_url};
use crate::driver::MediaKeysDriver;
use crate::metadata::{deck_duration_of, duration_of, metadata_of, secs_to_duration};
use crate::types::{MediaKeyEvent, MediaShellEvent, PlaybackState, TrackMetadata};

pub const POSITION_SYNC_INTERVAL: Duration = Duration::from_secs(2);

pub(crate) type ShellCallback = Arc<dyn Fn(MediaShellEvent) + Send + Sync>;

pub(crate) struct SessionArgs {
    pub driver: Arc<dyn MediaKeysDriver>,
    pub player: Player,
    pub store: Store,
    pub events_rx: Option<mpsc::UnboundedReceiver<MediaKeyEvent>>,
    pub shell_tx: broadcast::Sender<MediaShellEvent>,
    pub on_shell: Option<ShellCallback>,
    pub local_covers: Option<LocalCovers>,
    pub sync_interval: Duration,
}

struct Session {
    driver: Arc<dyn MediaKeysDriver>,
    player: Player,
    store: Store,
    shell_tx: broadcast::Sender<MediaShellEvent>,
    on_shell: Option<ShellCallback>,
    local_covers: Option<LocalCovers>,
    periodic_sync: bool,
    sync_interval: Duration,
    last_metadata: Option<TrackMetadata>,
    last_play_seq: Option<u64>,
    last_playing: Option<bool>,
}

pub(crate) async fn run(args: SessionArgs) {
    let periodic_sync = args.driver.periodic_position_sync();
    let mut player_rx = args.player.subscribe();
    let mut bus_rx = args.store.bus().subscribe();
    let mut events_rx = args.events_rx;
    let mut session = Session {
        driver: args.driver,
        player: args.player,
        store: args.store,
        shell_tx: args.shell_tx,
        on_shell: args.on_shell,
        local_covers: args.local_covers,
        periodic_sync,
        sync_interval: args.sync_interval,
        last_metadata: None,
        last_play_seq: None,
        last_playing: None,
    };

    let sync_sleep = tokio::time::sleep(args.sync_interval);
    tokio::pin!(sync_sleep);
    let mut timer_armed = false;

    session.sync_initial(&mut timer_armed, sync_sleep.as_mut());

    loop {
        tokio::select! {
            event = next_event(&mut events_rx) => {
                session.handle_key(event);
            }
            msg = player_rx.recv() => {
                match msg {
                    Ok(PlayerEvent::Track(start)) => {
                        session.on_track(&start, &mut timer_armed, sync_sleep.as_mut());
                    }
                    Ok(PlayerEvent::Playing(playing)) => {
                        session.on_playing(playing, &mut timer_armed, sync_sleep.as_mut());
                    }
                    Ok(PlayerEvent::Seek(pos) | PlayerEvent::Align(pos)) => {
                        session.on_seek(pos, &mut timer_armed, sync_sleep.as_mut());
                    }
                    Ok(PlayerEvent::Replay) => {
                        session.on_seek(0.0, &mut timer_armed, sync_sleep.as_mut());
                    }
                    Ok(PlayerEvent::Clear) => {
                        session.clear_if_needed(&mut timer_armed);
                    }
                    Ok(PlayerEvent::Ended(_)) => {
                        session.on_ended(&mut timer_armed);
                    }
                    Ok(
                        PlayerEvent::Volume(_)
                        | PlayerEvent::Speed { .. }
                        | PlayerEvent::Nudge(_)
                        | PlayerEvent::AbLoop(_)
                        | PlayerEvent::DropCopy,
                    ) => {}
                    Err(RecvError::Lagged(_)) => {
                        session.sync_full(&mut timer_armed, sync_sleep.as_mut());
                    }
                    Err(RecvError::Closed) => break,
                }
            }
            msg = bus_rx.recv() => {
                match msg {
                    Ok(Change::Slice(slice)) if is_metadata_slice(&slice.key) => {
                        session.on_slice(&mut timer_armed, sync_sleep.as_mut());
                    }
                    Ok(_) => {}
                    Err(RecvError::Lagged(_)) => {
                        session.sync_full(&mut timer_armed, sync_sleep.as_mut());
                    }
                    Err(RecvError::Closed) => break,
                }
            }
            () = &mut sync_sleep, if timer_armed => {
                session.on_position_tick(&mut timer_armed, sync_sleep.as_mut());
            }
        }
    }
}

impl Session {
    fn meta(&self, track: &Track) -> TrackMetadata {
        let mut meta = metadata_of(track, deck_duration_of(&self.store, &track.urn));
        if meta.cover_url.is_none()
            && let Some(covers) = &self.local_covers
            && let Some(path) = covers(&track.urn)
        {
            meta.cover_url = file_cover_url(&path);
        }
        meta
    }

    fn sync_initial(&mut self, timer_armed: &mut bool, sync_sleep: Pin<&mut Sleep>) {
        if self.player.current().is_some() {
            self.sync_full(timer_armed, sync_sleep);
        }
    }

    fn sync_full(&mut self, timer_armed: &mut bool, sync_sleep: Pin<&mut Sleep>) {
        let Some(track) = self.player.current() else {
            self.clear_if_needed(timer_armed);
            return;
        };
        let now = self.player.now();
        let meta = self.meta(&track);
        let playback = playback_of(now.playing, self.player.position());
        if self.last_metadata.as_ref() != Some(&meta) {
            self.driver.set_metadata(&meta);
            self.last_metadata = Some(meta);
        }
        self.driver.set_playback(playback);
        self.last_play_seq = Some(now.play_seq);
        self.last_playing = Some(now.playing);
        self.update_timer(now.playing, timer_armed, sync_sleep);
    }

    fn on_track(
        &mut self,
        start: &TrackStart,
        timer_armed: &mut bool,
        sync_sleep: Pin<&mut Sleep>,
    ) {
        if self.player.now().play_seq > start.play_seq {
            return;
        }
        let meta = self.meta(&start.track);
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

    fn on_playing(&mut self, playing: bool, timer_armed: &mut bool, sync_sleep: Pin<&mut Sleep>) {
        let Some(track) = self.player.current() else {
            self.clear_if_needed(timer_armed);
            return;
        };
        let meta = self.meta(&track);
        if self.last_metadata.as_ref() != Some(&meta) {
            self.driver.set_metadata(&meta);
            self.last_metadata = Some(meta);
        }
        self.driver
            .set_playback(playback_of(playing, self.player.position()));
        self.last_playing = Some(playing);
        self.update_timer(playing, timer_armed, sync_sleep);
    }

    fn on_seek(&mut self, pos: f64, timer_armed: &mut bool, sync_sleep: Pin<&mut Sleep>) {
        if self.player.current().is_none() {
            return;
        }
        let playing = self.player.now().playing;
        self.driver.set_playback(playback_of(playing, pos));
        self.last_playing = Some(playing);
        self.update_timer(playing, timer_armed, sync_sleep);
    }

    fn on_ended(&mut self, timer_armed: &mut bool) {
        if self.player.now().playing {
            return;
        }
        *timer_armed = false;
        if self.player.current().is_none() {
            self.clear_if_needed(timer_armed);
            return;
        }
        self.driver
            .set_playback(playback_of(false, self.player.position()));
        self.last_playing = Some(false);
    }

    fn on_slice(&mut self, timer_armed: &mut bool, sync_sleep: Pin<&mut Sleep>) {
        let Some(track) = self.player.current() else {
            self.clear_if_needed(timer_armed);
            return;
        };
        let meta = self.meta(&track);
        if self.last_metadata.as_ref() == Some(&meta) {
            return;
        }
        let now = self.player.now();
        self.driver.set_metadata(&meta);
        self.driver
            .set_playback(playback_of(now.playing, self.player.position()));
        self.last_metadata = Some(meta);
        self.last_play_seq = Some(now.play_seq);
        self.last_playing = Some(now.playing);
        self.update_timer(now.playing, timer_armed, sync_sleep);
    }

    fn on_position_tick(&mut self, timer_armed: &mut bool, sync_sleep: Pin<&mut Sleep>) {
        let now = self.player.now();
        if !now.playing || self.player.current().is_none() {
            *timer_armed = false;
            return;
        }
        self.driver
            .set_playback(playback_of(true, self.player.position()));
        sync_sleep.reset(Instant::now() + self.sync_interval);
    }

    fn clear_if_needed(&mut self, timer_armed: &mut bool) {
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

    fn handle_key(&self, event: MediaKeyEvent) {
        match event {
            MediaKeyEvent::Play => self.player.resume(),
            MediaKeyEvent::Pause | MediaKeyEvent::Stop => self.player.pause(),
            MediaKeyEvent::Toggle => self.player.toggle(),
            MediaKeyEvent::Next => self.player.next(),
            MediaKeyEvent::Previous => self.player.prev(),
            MediaKeyEvent::Seek(pos) => seek_absolute(&self.player, &self.store, pos),
            MediaKeyEvent::SeekRelative(offset) => seek_relative(&self.player, &self.store, offset),
            MediaKeyEvent::Raise => self.emit_shell(MediaShellEvent::Raise),
            MediaKeyEvent::Quit => self.emit_shell(MediaShellEvent::Quit),
        }
    }

    fn emit_shell(&self, event: MediaShellEvent) {
        let _ = self.shell_tx.send(event);
        if let Some(callback) = &self.on_shell {
            callback(event);
        }
    }
}

fn playback_of(playing: bool, pos_secs: f64) -> PlaybackState {
    let position = Some(secs_to_duration(pos_secs));
    if playing {
        PlaybackState::Playing { position }
    } else {
        PlaybackState::Paused { position }
    }
}

fn seek_absolute(player: &Player, store: &Store, pos: Duration) {
    let Some(track) = player.current() else {
        return;
    };
    let duration = duration_of(&track, deck_duration_of(store, &track.urn));
    player.seek(clamp_position(pos.as_secs_f64(), duration));
}

fn seek_relative(player: &Player, store: &Store, offset: f64) {
    if !offset.is_finite() {
        return;
    }
    let Some(track) = player.current() else {
        return;
    };
    let duration = duration_of(&track, deck_duration_of(store, &track.urn));
    player.seek(clamp_position(player.position() + offset, duration));
}

fn clamp_position(target: f64, duration: Option<Duration>) -> f64 {
    if !target.is_finite() {
        return 0.0;
    }
    match duration.map(|dur| dur.as_secs_f64()) {
        Some(limit) if limit > 0.0 => target.clamp(0.0, limit),
        _ => target.max(0.0),
    }
}

fn is_metadata_slice(key: &str) -> bool {
    key == DECK_KEY || key == QUEUE_KEY || key == NOW_KEY
}

async fn next_event(rx: &mut Option<mpsc::UnboundedReceiver<MediaKeyEvent>>) -> MediaKeyEvent {
    match rx {
        Some(receiver) => match receiver.recv().await {
            Some(event) => event,
            None => {
                *rx = None;
                std::future::pending().await
            }
        },
        None => std::future::pending().await,
    }
}
