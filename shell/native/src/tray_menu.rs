use std::sync::Arc;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use std::time::Instant;

use scd_host::Host;
use scd_paint::Scene;
use scd_surface::{SurfaceEvent, SurfaceWindow};
use scd_tray::{NativeMenuAction, NativeMenuController, NativeMenuModel, TrayAnchor, now_epoch_ms};
use tao::event::WindowEvent;
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};
use tao::window::WindowId;
use tokio::runtime::Handle;
use tokio::task::AbortHandle;

use crate::UserEvent;
use crate::events::TrayMenuEvent;
use crate::tray_menu_paint::MenuPaintState;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use crate::tray_menu_watch::create_and_attach_surface;
use crate::tray_menu_watch::spawn_menu_watcher;

#[derive(Default)]
pub struct TrayMenuState {
    surface: Option<SurfaceWindow>,
    paint: MenuPaintState,
    controller: NativeMenuController,
    model: Option<NativeMenuModel>,
    scene: Option<Scene>,
    visible: bool,
    watcher: Option<AbortHandle>,
}

impl TrayMenuState {
    pub fn owns(&self, id: WindowId) -> bool {
        self.surface.as_ref().is_some_and(|s| s.window_id() == id)
    }

    pub fn toggle(
        &mut self,
        target: &EventLoopWindowTarget<UserEvent>,
        proxy: &EventLoopProxy<UserEvent>,
        host: &Arc<Host>,
        runtime: &Handle,
        anchor: TrayAnchor,
    ) {
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        {
            let started = Instant::now();
            if !self.ensure_attached(target, proxy, host, runtime) {
                return;
            }
            if !self.visible {
                self.prepare_and_paint(proxy, host, true);
                let height = self.paint.last_height();
                host.tray().set_menu_height(height);
                host.tray().toggle_menu_window(anchor);
                let open_ms = started.elapsed().as_secs_f64() * 1000.0;
                tracing::info!(
                    tray_menu_open_ms = format_args!("{open_ms:.2}"),
                    height,
                    renders = self.paint.render_count(),
                    "native tray menu opened"
                );
            } else {
                host.tray().toggle_menu_window(anchor);
            }
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let _ = (target, proxy, host, runtime, anchor);
    }

    pub fn hide(&mut self, host: &Host) {
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        host.tray().hide_menu_window();
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let _ = host;
    }

    pub fn handle_event(
        &mut self,
        ev: TrayMenuEvent,
        proxy: &EventLoopProxy<UserEvent>,
        host: &Arc<Host>,
        runtime: &Handle,
    ) {
        match ev {
            TrayMenuEvent::Surface(se) => self.handle_surface_event(host, se),
            TrayMenuEvent::Visibility(v) => self.on_visibility(v, proxy, host, runtime),
            TrayMenuEvent::SliceChanged if self.visible => {
                self.prepare_and_paint(proxy, host, false);
            }
            TrayMenuEvent::ClockTick if self.visible => {
                if self
                    .model
                    .as_mut()
                    .is_some_and(|m| m.update_clock_from_store(host.app().store(), now_epoch_ms()))
                {
                    self.paint_current(host, true);
                }
            }
            TrayMenuEvent::SleepTick if self.visible => {
                if self
                    .model
                    .as_mut()
                    .is_some_and(|m| m.refresh_sleep_countdown(now_epoch_ms()))
                {
                    self.paint_current(host, false);
                }
            }
            TrayMenuEvent::CoverReady if self.paint.drain_covers() && self.visible => {
                self.paint_current(host, false);
            }
            _ => {}
        }
    }

    pub fn handle_window_event(&mut self, host: &Host, event: &WindowEvent<'_>) {
        match event {
            WindowEvent::CloseRequested => self.hide(host),
            WindowEvent::Destroyed => {
                self.close();
                host.drop_surface("tray_menu");
            }
            _ => {
                let translated = self
                    .surface
                    .as_mut()
                    .and_then(|s| s.translate_window_event(event));
                if let Some(inp) = translated {
                    self.handle_surface_event(host, SurfaceEvent::Input(inp));
                }
            }
        }
    }

    pub fn close(&mut self) {
        if let Some(handle) = self.watcher.take() {
            handle.abort();
        }
        self.visible = false;
        self.surface = None;
    }

    fn on_visibility(
        &mut self,
        visible: bool,
        proxy: &EventLoopProxy<UserEvent>,
        host: &Arc<Host>,
        runtime: &Handle,
    ) {
        self.visible = visible;
        if visible {
            if self.watcher.is_none() {
                let (playing, live_sleep) = self
                    .model
                    .as_ref()
                    .map(|m| (m.is_clock_ticking(), m.has_live_sleep_timer()))
                    .unwrap_or((false, false));
                self.watcher = Some(spawn_menu_watcher(
                    proxy.clone(),
                    Arc::clone(host),
                    runtime,
                    playing,
                    live_sleep,
                ));
            }
        } else {
            if let Some(handle) = self.watcher.take() {
                handle.abort();
            }
            self.controller.reset_on_hide();
        }
    }

    fn handle_surface_event(&mut self, host: &Host, event: SurfaceEvent) {
        if !self.visible {
            return;
        }
        let (changed, action) = match (&self.scene, &self.model, event) {
            (Some(scene), Some(model), SurfaceEvent::Input(inp)) => {
                self.controller.handle_input(scene, model, &inp)
            }
            (_, Some(model), SurfaceEvent::A11y(act)) => self.controller.handle_a11y(model, &act),
            _ => (false, None),
        };
        if changed {
            self.paint_current(host, false);
        }
        if let Some(act) = action {
            if let NativeMenuAction::Seek(pos) = act
                && let Some(model) = self.model.as_mut()
                && let Some(np) = model.now_playing.as_mut()
            {
                np.position_sec = pos;
                self.paint_current(host, true);
            }
            host.execute_tray_menu_action(act);
        }
    }

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    fn ensure_attached(
        &mut self,
        target: &EventLoopWindowTarget<UserEvent>,
        proxy: &EventLoopProxy<UserEvent>,
        host: &Host,
        runtime: &Handle,
    ) -> bool {
        if self.surface.is_some() {
            return true;
        }
        self.paint.ensure_covers(host, runtime);
        self.surface = create_and_attach_surface(target, proxy, host);
        self.surface.is_some()
    }

    fn prepare_and_paint(
        &mut self,
        proxy: &EventLoopProxy<UserEvent>,
        host: &Host,
        force_sync: bool,
    ) {
        if force_sync {
            host.sync_tray_menu_activity();
        }
        let model = NativeMenuModel::from_store(
            host.app().store(),
            &host.app().config().version,
            now_epoch_ms(),
        );
        if let Some(surface) = self.surface.as_mut() {
            self.paint.sync_theme_and_icons(surface, host, &model);
            self.paint.request_cover(surface, proxy, &model);
            self.scene = self.paint.paint(
                surface,
                &mut self.controller,
                host,
                &model,
                self.visible,
                false,
            );
        }
        self.model = Some(model);
    }

    fn paint_current(&mut self, host: &Host, is_clock_tick: bool) {
        let (Some(model), Some(surface)) = (&self.model, &mut self.surface) else {
            return;
        };
        self.scene = self.paint.paint(
            surface,
            &mut self.controller,
            host,
            model,
            self.visible,
            is_clock_tick,
        );
    }
}
