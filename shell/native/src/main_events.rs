use std::sync::Arc;

use sc_app::PortError;
use scd_host::Host;
use tao::event::WindowEvent;
use tao::event_loop::{ControlFlow, EventLoopProxy};
use tao::window::Fullscreen;
use tokio::runtime::Handle;
use wry::WebContext;

use crate::UserEvent;
use crate::config::MAIN_LABEL;
use crate::main_window::MainWindowHost;
use crate::window_port::WindowCmd;

impl MainWindowHost {
    pub fn handle_cmd(
        &mut self,
        cmd: WindowCmd,
        host: &Host,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
        control_flow: &mut ControlFlow,
    ) {
        match cmd {
            WindowCmd::Minimize(reply) => {
                self.request_minimize(host, proxy, runtime);
                let _ = reply.send(Ok(()));
            }
            WindowCmd::ToggleMaximize(reply) => {
                let next = !self.window.is_maximized();
                self.window.set_maximized(next);
                self.bounds.record(&self.window);
                let _ = reply.send(Ok(()));
            }
            WindowCmd::Close(reply) => {
                self.handle_close_request(host, control_flow);
                let _ = reply.send(Ok(()));
            }
            WindowCmd::StartDrag(reply) => {
                let out = self
                    .window
                    .drag_window()
                    .map_err(|error| PortError::new(error.to_string()));
                let _ = reply.send(out);
            }
            WindowCmd::SetFullscreen(fullscreen, reply) => {
                let mode = fullscreen.then_some(Fullscreen::Borderless(None));
                self.window.set_fullscreen(mode);
                self.report(host);
                let _ = reply.send(Ok(()));
            }
            WindowCmd::IsFullscreen(reply) => {
                let _ = reply.send(Ok(self.window.fullscreen().is_some()));
            }
        }
    }

    pub fn handle_window_event(
        &mut self,
        event: &WindowEvent<'_>,
        web_context: &mut WebContext,
        host: &Arc<Host>,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
        control_flow: &mut ControlFlow,
    ) {
        match event {
            WindowEvent::CloseRequested => self.handle_close_request(host, control_flow),
            WindowEvent::Focused(focused) => {
                #[cfg(windows)]
                if *focused
                    && !self.minimize.is_snapshot_displayed()
                    && let Some(view) = &self.webview
                {
                    let _ = view.focus();
                }
                if *focused
                    && self.minimize.needs_restore_on_visible()
                    && (!self.window.is_minimized() || cfg!(target_os = "linux"))
                {
                    self.stop_occlusion_poll();
                    self.restore_if_minimized(web_context, host, proxy, runtime, false);
                    return;
                }
                self.on_main_focus_occlusion(*focused, proxy, runtime);
                if !self.is_snapshot_capture_pending() && !self.minimize.is_restoring() {
                    self.visibility.on_main_focus(
                        &self.window,
                        self.webview.as_ref(),
                        host,
                        *focused,
                        proxy,
                        runtime,
                    );
                }
                self.report(host);
            }
            WindowEvent::Resized(size) => {
                self.snapshot.on_resized(
                    &self.window,
                    *size,
                    self.webview.as_ref(),
                    self.minimize.is_restoring(),
                );
                self.bounds.record(&self.window);
                if !self.is_snapshot_capture_pending() && !self.minimize.is_restoring() {
                    self.visibility.sync_main(
                        &self.window,
                        self.webview.as_ref(),
                        host,
                        Some(size),
                    );
                }
                self.report(host);
            }
            WindowEvent::Moved(_) => {
                self.bounds.record(&self.window);
                if !self.is_snapshot_capture_pending() && !self.minimize.is_restoring() {
                    self.visibility
                        .sync_main(&self.window, self.webview.as_ref(), host, None);
                }
                self.report(host);
            }
            WindowEvent::ScaleFactorChanged { .. } => self.apply_zoom(host),
            WindowEvent::Destroyed => {
                self.bounds.save();
                self.drop_webview();
                host.drop_surface(MAIN_LABEL);
            }
            _ => {}
        }
    }

    pub(crate) fn handle_close_request(&mut self, host: &Host, control_flow: &mut ControlFlow) {
        match host.request_close() {
            scd_tray::CloseDecision::HideToTray => self.hide_to_tray(host),
            scd_tray::CloseDecision::Ask => {}
            scd_tray::CloseDecision::Quit => {
                self.bounds.record(&self.window);
                self.bounds.save();
                *control_flow = ControlFlow::Exit;
            }
        }
    }
}
