use std::sync::Arc;

use sc_app::PortError;
use scd_host::Host;
use tao::event::WindowEvent;
#[cfg(windows)]
use tao::event::{ElementState, MouseButton};
use tao::event_loop::{ControlFlow, EventLoopProxy};
#[cfg(windows)]
use tao::keyboard::KeyCode;
use tao::window::Fullscreen;
use tokio::runtime::Handle;
use wry::WebContext;

use crate::UserEvent;
use crate::config::MAIN_LABEL;
use crate::main_window::MainWindowHost;
#[cfg(windows)]
use crate::snapshot::OverlayInput;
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
                if self.load_error.is_active() {
                    return;
                }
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
                self.bounds.record(&self.window);
                if self.load_error.is_active() {
                    self.load_error.on_resized(
                        &self.window,
                        &mut self.snapshot,
                        host,
                        &self.bg_hex,
                    );
                    return;
                }
                self.snapshot.on_resized(
                    &self.window,
                    *size,
                    self.webview.as_ref(),
                    self.minimize.is_restoring(),
                );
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
                if self.load_error.is_active() {
                    return;
                }
                if !self.is_snapshot_capture_pending() && !self.minimize.is_restoring() {
                    self.visibility
                        .sync_main(&self.window, self.webview.as_ref(), host, None);
                }
                self.report(host);
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                if self.load_error.is_active() {
                    self.load_error.on_resized(
                        &self.window,
                        &mut self.snapshot,
                        host,
                        &self.bg_hex,
                    );
                } else {
                    self.apply_zoom(host);
                }
            }
            #[cfg(windows)]
            WindowEvent::CursorMoved { position, .. } if self.load_error.is_active() => {
                let scale = self.window.scale_factor().max(1.0);
                self.on_load_error_input(
                    OverlayInput::Move((position.x / scale) as f32, (position.y / scale) as f32),
                    web_context,
                    host,
                    proxy,
                    runtime,
                    control_flow,
                );
            }
            #[cfg(windows)]
            WindowEvent::CursorLeft { .. } if self.load_error.is_active() => {
                self.on_load_error_input(
                    OverlayInput::Leave,
                    web_context,
                    host,
                    proxy,
                    runtime,
                    control_flow,
                );
            }
            #[cfg(windows)]
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } if self.load_error.is_active() => {
                let (x, y) = self.load_error.last_cursor();
                let input = match state {
                    ElementState::Pressed => OverlayInput::Down(x, y),
                    ElementState::Released => OverlayInput::Up(x, y),
                    _ => return,
                };
                self.on_load_error_input(input, web_context, host, proxy, runtime, control_flow);
            }
            #[cfg(windows)]
            WindowEvent::KeyboardInput { event, .. }
                if self.load_error.is_active() && event.state == ElementState::Pressed =>
            {
                let input = match event.physical_key {
                    KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
                        OverlayInput::RetryKey
                    }
                    KeyCode::Escape => OverlayInput::CloseKey,
                    _ => return,
                };
                self.on_load_error_input(input, web_context, host, proxy, runtime, control_flow);
            }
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
            scd_tray::CloseDecision::Ask => {
                if self.load_error.is_active() {
                    self.bounds.record(&self.window);
                    self.bounds.save();
                    *control_flow = ControlFlow::Exit;
                }
            }
            scd_tray::CloseDecision::Quit => {
                self.bounds.record(&self.window);
                self.bounds.save();
                *control_flow = ControlFlow::Exit;
            }
        }
    }
}
