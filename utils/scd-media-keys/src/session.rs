use std::sync::{Arc, Weak};
use std::time::Duration;

use sc_app::{Change, Store};
use sc_player::{Player, PlayerEvent};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::{broadcast, mpsc};

use self::feed::{is_metadata_slice, next_event};
use crate::cover::{LocalCovers, RemoteCoverCache};
use crate::driver::MediaKeysDriver;
use crate::headset::{HeadsetKey, HookSlot, Replay};
use crate::types::{MediaKeyEvent, MediaShellEvent, TrackMetadata};

pub const POSITION_SYNC_INTERVAL: Duration = Duration::from_secs(2);

mod feed;
mod keys;
mod state;

pub(crate) type ShellCallback = Arc<dyn Fn(MediaShellEvent) + Send + Sync>;

pub(crate) struct SessionDeps {
    pub player: Player,
    pub store: Store,
}

pub(crate) struct SessionArgs {
    pub driver: Arc<dyn MediaKeysDriver>,
    pub deps: Weak<SessionDeps>,
    pub player_rx: broadcast::Receiver<PlayerEvent>,
    pub bus_rx: broadcast::Receiver<Change>,
    pub events_rx: Option<mpsc::UnboundedReceiver<MediaKeyEvent>>,
    pub shell_tx: broadcast::Sender<MediaShellEvent>,
    pub headset: HookSlot,
    pub on_shell: Option<ShellCallback>,
    pub local_covers: Option<LocalCovers>,
    pub remote_covers: Option<Arc<RemoteCoverCache>>,
    pub sync_interval: Duration,
}

struct Session {
    driver: Arc<dyn MediaKeysDriver>,
    shell_tx: broadcast::Sender<MediaShellEvent>,
    headset: HookSlot,
    replay: Replay,
    on_shell: Option<ShellCallback>,
    local_covers: Option<LocalCovers>,
    remote_covers: Option<Arc<RemoteCoverCache>>,
    cover_tx: mpsc::UnboundedSender<(String, String)>,
    pending_cover_url: Option<String>,
    periodic_sync: bool,
    sync_interval: Duration,
    last_metadata: Option<TrackMetadata>,
    last_play_seq: Option<u64>,
    last_playing: Option<bool>,
}

pub(crate) async fn run(args: SessionArgs) {
    let periodic_sync = args.driver.periodic_position_sync();
    let deps_weak = args.deps;
    let mut player_rx = args.player_rx;
    let mut bus_rx = args.bus_rx;
    let mut events_rx = args.events_rx;
    let (replay_tx, mut replay_rx) = mpsc::unbounded_channel::<HeadsetKey>();
    let (cover_tx, mut cover_rx) = mpsc::unbounded_channel::<(String, String)>();
    let replay: Replay = Arc::new(move |key| {
        let _ = replay_tx.send(key);
    });
    let mut session = Session {
        driver: args.driver,
        shell_tx: args.shell_tx,
        headset: args.headset,
        replay,
        on_shell: args.on_shell,
        local_covers: args.local_covers,
        remote_covers: args.remote_covers,
        cover_tx,
        pending_cover_url: None,
        periodic_sync,
        sync_interval: args.sync_interval,
        last_metadata: None,
        last_play_seq: None,
        last_playing: None,
    };

    let sync_sleep = tokio::time::sleep(args.sync_interval);
    tokio::pin!(sync_sleep);
    let mut timer_armed = false;

    if let Some(deps) = deps_weak.upgrade() {
        session.sync_initial(&deps, &mut timer_armed, sync_sleep.as_mut());
    } else {
        return;
    }

    loop {
        tokio::select! {
            event = next_event(&mut events_rx) => {
                let Some(deps) = deps_weak.upgrade() else { break };
                session.handle_key(&deps, event);
            }
            Some(key) = replay_rx.recv() => {
                let Some(deps) = deps_weak.upgrade() else { break };
                session.apply_key(&deps, key.event());
            }
            Some((source_url, file_url)) = cover_rx.recv() => {
                let Some(deps) = deps_weak.upgrade() else { break };
                session.on_cover_ready(&deps, &source_url, file_url);
            }
            msg = player_rx.recv() => {
                let Some(deps) = deps_weak.upgrade() else { break };
                match msg {
                    Ok(PlayerEvent::Track(start)) => {
                        session.on_track(&deps, &start, &mut timer_armed, sync_sleep.as_mut());
                    }
                    Ok(PlayerEvent::Playing(playing)) => {
                        session.on_playing(&deps, playing, &mut timer_armed, sync_sleep.as_mut());
                    }
                    Ok(PlayerEvent::Seek(pos) | PlayerEvent::Align(pos)) => {
                        session.on_seek(&deps, pos, &mut timer_armed, sync_sleep.as_mut());
                    }
                    Ok(PlayerEvent::Replay) => {
                        session.on_seek(&deps, 0.0, &mut timer_armed, sync_sleep.as_mut());
                    }
                    Ok(PlayerEvent::Clear) => {
                        session.clear_if_needed(&mut timer_armed);
                    }
                    Ok(PlayerEvent::Ended(_)) => {
                        session.on_ended(&deps, &mut timer_armed);
                    }
                    Ok(
                        PlayerEvent::Volume(_)
                        | PlayerEvent::Speed { .. }
                        | PlayerEvent::Nudge(_)
                        | PlayerEvent::AbLoop(_)
                        | PlayerEvent::Fade(_)
                        | PlayerEvent::DropCopy,
                    ) => {}
                    Err(RecvError::Lagged(_)) => {
                        session.sync_full(&deps, &mut timer_armed, sync_sleep.as_mut());
                    }
                    Err(RecvError::Closed) => break,
                }
            }
            msg = bus_rx.recv() => {
                let Some(deps) = deps_weak.upgrade() else { break };
                match msg {
                    Ok(Change::Slice(slice)) if is_metadata_slice(&slice.key) => {
                        session.on_slice(&deps, &mut timer_armed, sync_sleep.as_mut());
                    }
                    Ok(_) => {}
                    Err(RecvError::Lagged(_)) => {
                        session.sync_full(&deps, &mut timer_armed, sync_sleep.as_mut());
                    }
                    Err(RecvError::Closed) => break,
                }
            }
            () = &mut sync_sleep, if timer_armed => {
                let Some(deps) = deps_weak.upgrade() else { break };
                session.on_position_tick(&deps, &mut timer_armed, sync_sleep.as_mut());
            }
        }
    }
}
