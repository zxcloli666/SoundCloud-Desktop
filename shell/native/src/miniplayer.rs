use std::path::Path;
use std::sync::Arc;

use scd_host::{Host, MiniPlayerCommand};
use scd_miniplayer::{
    MiniPlayerController, MiniPlayerGameLook, MiniPlayerMode, MiniPlayerModel, PositionStore,
    now_epoch_ms,
};
use scd_paint::Scene;
use scd_surface::{SurfaceEvent, SurfaceWindow};
use scd_tray::TrayAnchor;
use tao::event::WindowEvent;
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};
use tao::window::WindowId;
use tokio::runtime::Handle;
use tokio::task::AbortHandle;

use crate::UserEvent;
use crate::events::MiniPlayerEvent;
use crate::miniplayer_drag::{OverlayDrag, record_position, sync_surface_props};
use crate::miniplayer_paint::MiniPlayerPaintState;
use crate::miniplayer_watch::{create_miniplayer_surface, spawn_miniplayer_watcher};

pub struct MiniPlayerState {
    pub(crate) surface: Option<SurfaceWindow>,
    pub(crate) paint: MiniPlayerPaintState,
    pub(crate) controller: MiniPlayerController,
    pub(crate) positions: PositionStore,
    pub(crate) model: Option<MiniPlayerModel>,
    pub(crate) scene: Option<Scene>,
    pub(crate) visible: bool,
    pub(crate) last_mode: MiniPlayerMode,
    pub(crate) last_look: MiniPlayerGameLook,
    pub(crate) last_solid: bool,
    pub(crate) last_click_through: bool,
    pub(crate) last_anchor: TrayAnchor,
    pub(crate) overlay_drag: Option<OverlayDrag>,
    watcher: Option<AbortHandle>,
}

impl MiniPlayerState {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            surface: None,
            paint: MiniPlayerPaintState::default(),
            controller: MiniPlayerController::default(),
            positions: PositionStore::load(data_dir),
            model: None,
            scene: None,
            visible: false,
            last_mode: MiniPlayerMode::Normal,
            last_look: MiniPlayerGameLook::Compact,
            last_solid: false,
            last_click_through: false,
            last_anchor: TrayAnchor {
                cursor_x: None,
                cursor_y: None,
                rect: None,
            },
            overlay_drag: None,
            watcher: None,
        }
    }

    pub fn owns(&self, id: WindowId) -> bool {
        self.surface.as_ref().is_some_and(|s| s.window_id() == id)
    }

    pub fn remember_anchor(&mut self, anchor: TrayAnchor) {
        self.last_anchor = anchor;
    }

    pub fn toggle_with_anchor(
        &mut self,
        target: &EventLoopWindowTarget<UserEvent>,
        proxy: &EventLoopProxy<UserEvent>,
        host: &Arc<Host>,
        runtime: &Handle,
        anchor: TrayAnchor,
    ) {
        self.last_anchor = anchor;
        if self.visible {
            self.hide(host);
        } else {
            self.show(target, proxy, host, runtime);
        }
    }

    pub fn handle_event(
        &mut self,
        ev: MiniPlayerEvent,
        target: &EventLoopWindowTarget<UserEvent>,
        proxy: &EventLoopProxy<UserEvent>,
        host: &Arc<Host>,
        runtime: &Handle,
    ) {
        match ev {
            MiniPlayerEvent::Command(cmd) => match cmd {
                MiniPlayerCommand::Open => self.show(target, proxy, host, runtime),
                MiniPlayerCommand::Close => self.hide(host),
                MiniPlayerCommand::Toggle => {
                    if self.visible {
                        self.hide(host);
                    } else {
                        self.show(target, proxy, host, runtime);
                    }
                }
                MiniPlayerCommand::Sync if self.visible => self.sync_and_paint(proxy, host),
                MiniPlayerCommand::Sync => {}
            },
            MiniPlayerEvent::Surface(se) => self.handle_surface_event(proxy, host, se),
            MiniPlayerEvent::SliceChanged if self.visible => self.sync_and_paint(proxy, host),
            MiniPlayerEvent::ClockTick if self.visible => {
                if self
                    .model
                    .as_mut()
                    .is_some_and(|m| m.update_clock_from_store(host.app().store(), now_epoch_ms()))
                {
                    self.paint_current(true);
                }
            }
            MiniPlayerEvent::CoverReady if self.paint.drain_covers() && self.visible => {
                self.paint_current(false);
            }
            MiniPlayerEvent::WaveformReady { urn, bars } => {
                if self.paint.set_waveform(urn, bars) && self.visible {
                    self.sync_and_paint(proxy, host);
                }
            }
            _ => {}
        }
    }

    pub fn handle_window_event(
        &mut self,
        proxy: &EventLoopProxy<UserEvent>,
        host: &Host,
        event: &WindowEvent<'_>,
    ) {
        match event {
            WindowEvent::CloseRequested => self.hide(host),
            WindowEvent::Destroyed => self.close(host),
            WindowEvent::Moved(_) if self.visible && self.overlay_drag.is_none() => {
                if let Some(surface) = self.surface.as_ref() {
                    record_position(surface, &mut self.positions, self.last_mode);
                }
            }
            _ => {
                let translated = self
                    .surface
                    .as_mut()
                    .and_then(|s| s.translate_window_event(event));
                if let Some(inp) = translated {
                    self.handle_surface_event(proxy, host, SurfaceEvent::Input(inp));
                }
            }
        }
    }

    pub fn close(&mut self, host: &Host) {
        self.overlay_drag = None;
        if let Some(handle) = self.watcher.take() {
            handle.abort();
        }
        self.paint.abort_waveform();
        if self.visible
            && let Some(surface) = self.surface.as_ref()
        {
            record_position(surface, &mut self.positions, self.last_mode);
            self.positions.persist();
        }
        self.visible = false;
        self.surface = None;
        host.set_surface("miniplayer", false);
        host.miniplayer().set_open_state(false);
    }

    fn show(
        &mut self,
        target: &EventLoopWindowTarget<UserEvent>,
        proxy: &EventLoopProxy<UserEvent>,
        host: &Arc<Host>,
        runtime: &Handle,
    ) {
        if self.visible {
            return;
        }
        let status = host.miniplayer().status();
        let solid = host
            .app()
            .store()
            .get(scd_settings::SLICE_KEY)
            .and_then(|s| s.value.get("miniPlayerSolid")?.as_bool())
            .unwrap_or(false);
        if self.surface.is_none() {
            self.paint.ensure_covers(host, runtime);
            let Some(surface) = create_miniplayer_surface(
                target,
                proxy,
                host,
                status.mode,
                status.game_look,
                solid,
            ) else {
                return;
            };
            self.last_mode = status.mode;
            self.last_look = status.game_look;
            self.last_solid = solid;
            self.last_click_through = false;
            self.surface = Some(surface);
        }
        self.visible = true;
        host.set_surface("miniplayer", true);
        host.miniplayer().set_open_state(true);

        if self.last_anchor.cursor_x.is_none()
            && self.last_anchor.cursor_y.is_none()
            && self.last_anchor.rect.is_none()
        {
            self.last_anchor.rect = host.tray().icon_rect();
        }
        if let Some(surface) = self.surface.as_mut() {
            sync_surface_props(
                surface,
                &mut self.positions,
                &self.last_anchor,
                &mut self.last_mode,
                &mut self.last_look,
                &mut self.last_solid,
                &mut self.last_click_through,
                status.mode,
                status.game_look,
                solid,
                status.click_through,
                true,
            );
        }
        self.sync_and_paint(proxy, host);
        if let Some(surface) = self.surface.as_mut() {
            surface.set_visible(true);
            #[cfg(target_os = "linux")]
            self.paint.present_full(surface);
        }
        if self.watcher.is_none() {
            let playing = self
                .model
                .as_ref()
                .and_then(|m| m.track.as_ref())
                .is_some_and(|t| t.playing);
            self.watcher = Some(spawn_miniplayer_watcher(
                proxy.clone(),
                Arc::clone(host),
                runtime,
                playing,
            ));
        }
        tracing::info!(
            mode = ?status.mode,
            look = ?status.game_look,
            renders = self.paint.render_count(),
            "native mini-player opened"
        );
    }

    fn hide(&mut self, host: &Host) {
        if !self.visible {
            return;
        }
        self.overlay_drag = None;
        if let Some(surface) = self.surface.as_ref() {
            record_position(surface, &mut self.positions, self.last_mode);
            self.positions.persist();
        }
        if let Some(handle) = self.watcher.take() {
            handle.abort();
        }
        if let Some(surface) = self.surface.as_mut() {
            surface.set_frame_pacing(None, None);
            let _ = surface.set_click_through(false);
            surface.set_visible(false);
        }
        self.controller.reset_on_hide();
        self.visible = false;
        self.last_click_through = false;
        host.set_surface("miniplayer", false);
        host.miniplayer().set_open_state(false);
    }
}
