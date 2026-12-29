use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use sc_app::{Builder, Change, Slice};
use scd_hotkeys::{HotkeyAction, HotkeysHandle};
use scd_settings::{DesktopSettingsHandle, MiniPlayerGameLook, MiniPlayerMode};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::miniplayer_actions::register_rpcs;

pub const MINIPLAYER_SLICE_KEY: &str = "miniplayer.status";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct MiniPlayerStatus {
    pub open: bool,
    pub mode: MiniPlayerMode,
    pub game_look: MiniPlayerGameLook,
    pub game_animations: bool,
    pub click_through: bool,
    pub on_top_available: bool,
    pub on_top_unavailable_reason: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiniPlayerCommand {
    Open,
    Close,
    Toggle,
    Sync,
}

struct RuntimeState {
    open: bool,
    click_through: bool,
    on_top_available: bool,
    on_top_unavailable_reason: Option<String>,
}

#[derive(Clone)]
pub struct MiniPlayerHandle {
    slice: Slice<MiniPlayerStatus>,
    desktop: DesktopSettingsHandle,
    hotkeys: Arc<OnceLock<HotkeysHandle>>,
    state: Arc<Mutex<RuntimeState>>,
    cmd_tx: broadcast::Sender<MiniPlayerCommand>,
}

impl MiniPlayerHandle {
    pub fn status(&self) -> MiniPlayerStatus {
        self.slice.get()
    }

    pub fn slice(&self) -> &Slice<MiniPlayerStatus> {
        &self.slice
    }

    pub fn subscribe(&self) -> broadcast::Receiver<MiniPlayerCommand> {
        self.cmd_tx.subscribe()
    }

    pub fn bind_hotkeys(&self, hotkeys: HotkeysHandle) {
        let _ = self.hotkeys.set(hotkeys);
        self.sync_forced_hotkeys();
    }

    pub fn enabled(&self) -> bool {
        self.desktop.read(|settings| !settings.disable_mini_player)
    }

    pub fn open(&self) {
        if self.enabled() {
            let _ = self.cmd_tx.send(MiniPlayerCommand::Open);
        }
    }

    pub fn close(&self) {
        let _ = self.cmd_tx.send(MiniPlayerCommand::Close);
    }

    pub fn toggle(&self) {
        if self.enabled() {
            let _ = self.cmd_tx.send(MiniPlayerCommand::Toggle);
        }
    }

    pub fn set_open_state(&self, open: bool) {
        {
            let mut st = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            st.open = open;
            if !open {
                st.click_through = false;
            }
        }
        self.publish();
    }

    pub fn set_on_top_capability(&self, available: bool, reason: Option<String>) {
        {
            let mut st = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            st.on_top_available = available;
            st.on_top_unavailable_reason = reason;
        }
        self.publish();
    }

    pub fn set_mode(&self, mode: MiniPlayerMode) -> MiniPlayerStatus {
        if !self.enabled() {
            return self.status();
        }
        if mode == MiniPlayerMode::Normal {
            let mut st = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            st.click_through = false;
        }
        let _ = self.desktop.update(|s| {
            s.mini_player_mode = mode;
        });
        let status = self.publish();
        let _ = self.cmd_tx.send(MiniPlayerCommand::Sync);
        status
    }

    pub fn toggle_mode(&self) -> MiniPlayerStatus {
        let next = match self.desktop.get().mini_player_mode {
            MiniPlayerMode::Normal => MiniPlayerMode::Game,
            MiniPlayerMode::Game => MiniPlayerMode::Normal,
        };
        self.set_mode(next)
    }

    pub fn set_click_through(&self, enabled: bool) -> Result<MiniPlayerStatus, String> {
        let cfg = self.desktop.get();
        if cfg.disable_mini_player {
            return Err("mini_player_disabled".to_owned());
        }
        if enabled {
            if cfg.mini_player_mode != MiniPlayerMode::Game {
                return Err("click-through is only available in game mode".to_owned());
            }
            if cfg
                .global_hotkeys
                .mini_player_click_through
                .trim()
                .is_empty()
            {
                return Err(
                    "assign a click-through hotkey before enabling click-through".to_owned(),
                );
            }
        }
        {
            let mut st = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            st.click_through = enabled;
        }
        let status = self.publish();
        tracing::info!(
            enabled = status.click_through,
            mode = ?status.mode,
            open = status.open,
            "mini-player click-through updated"
        );
        let _ = self.cmd_tx.send(MiniPlayerCommand::Sync);
        Ok(status)
    }

    pub fn toggle_click_through(&self) -> Result<MiniPlayerStatus, String> {
        let next = !self.status().click_through;
        self.set_click_through(next)
    }

    fn publish(&self) -> MiniPlayerStatus {
        let cfg = self.desktop.get();
        let status = {
            let mut st = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if cfg.mini_player_mode != MiniPlayerMode::Game
                || cfg
                    .global_hotkeys
                    .mini_player_click_through
                    .trim()
                    .is_empty()
            {
                st.click_through = false;
            }
            MiniPlayerStatus {
                open: st.open,
                mode: cfg.mini_player_mode,
                game_look: cfg.mini_player_game_look,
                game_animations: cfg.mini_player_game_animations,
                click_through: st.click_through,
                on_top_available: st.on_top_available,
                on_top_unavailable_reason: st.on_top_unavailable_reason.clone(),
            }
        };
        self.slice.set_if_changed(status.clone());
        self.sync_forced_hotkeys();
        status
    }

    fn sync_forced_hotkeys(&self) {
        let Some(hk) = self.hotkeys.get() else {
            return;
        };
        let status = self.slice.get();
        if self.enabled()
            && (status.click_through || (status.open && status.mode == MiniPlayerMode::Game))
        {
            hk.set_forced_actions(&[
                HotkeyAction::MiniPlayerClickThrough,
                HotkeyAction::MiniPlayerMode,
            ]);
        } else {
            hk.set_forced_actions(&[]);
        }
    }
}

pub fn register(
    app: &mut Builder,
    desktop: DesktopSettingsHandle,
) -> (MiniPlayerHandle, AbortHandle) {
    let cfg = desktop.get();
    let (on_top_available, on_top_unavailable_reason) = initial_on_top_capability();
    let initial = MiniPlayerStatus {
        open: false,
        mode: cfg.mini_player_mode,
        game_look: cfg.mini_player_game_look,
        game_animations: cfg.mini_player_game_animations,
        click_through: false,
        on_top_available,
        on_top_unavailable_reason: on_top_unavailable_reason.clone(),
    };
    let slice = app.slice(MINIPLAYER_SLICE_KEY, initial);
    let (cmd_tx, _) = broadcast::channel(32);
    let handle = MiniPlayerHandle {
        slice,
        desktop: desktop.clone(),
        hotkeys: Arc::new(OnceLock::new()),
        state: Arc::new(Mutex::new(RuntimeState {
            open: false,
            click_through: false,
            on_top_available,
            on_top_unavailable_reason,
        })),
        cmd_tx,
    };
    app.provide(handle.clone());
    register_rpcs(app);

    let mut bus = app.store().bus().subscribe();
    let follower = handle.clone();
    let task = app
        .runtime()
        .spawn(async move {
            loop {
                match bus.recv().await {
                    Ok(Change::Slice(s)) if &*s.key != scd_settings::SLICE_KEY => continue,
                    Ok(Change::Event(_)) => continue,
                    Err(RecvError::Closed) => return,
                    Ok(Change::Slice(_)) | Err(RecvError::Lagged(_)) => {}
                }
                let prev = follower.status();
                let next = follower.publish();
                if next.open && !follower.enabled() {
                    follower.close();
                } else if prev != next {
                    let _ = follower.cmd_tx.send(MiniPlayerCommand::Sync);
                }
            }
        })
        .abort_handle();

    (handle, task)
}

fn initial_on_top_capability() -> (bool, Option<String>) {
    #[cfg(target_os = "linux")]
    {
        let on_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some()
            || std::env::var("XDG_SESSION_TYPE")
                .map(|v| v.eq_ignore_ascii_case("wayland"))
                .unwrap_or(false);
        let is_gnome = std::env::var("XDG_CURRENT_DESKTOP")
            .map(|v| v.to_ascii_uppercase().contains("GNOME"))
            .unwrap_or(false);
        if on_wayland && is_gnome {
            return (
                false,
                Some("compositor lacks zwlr_layer_shell_v1 (GNOME Wayland)".to_owned()),
            );
        }
    }
    (true, None)
}
