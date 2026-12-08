use std::sync::Arc;

use scd_host::Host;
use scd_tray::TrayAnchor;
use tao::event::WindowEvent;
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};
use tao::window::WindowId;
use tokio::runtime::Handle;

use crate::UserEvent;

#[derive(Default)]
pub struct TrayMenuState {}

impl TrayMenuState {
    pub fn owns(&self, _id: WindowId) -> bool {
        false
    }

    pub fn toggle(
        &mut self,
        _target: &EventLoopWindowTarget<UserEvent>,
        _proxy: &EventLoopProxy<UserEvent>,
        _host: &Arc<Host>,
        _runtime: &Handle,
        _anchor: TrayAnchor,
    ) {
    }

    pub fn hide(&mut self, _host: &Host) {}

    pub fn handle_window_event(&mut self, _host: &Host, _event: &WindowEvent<'_>) {}

    pub fn close(&mut self) {}
}
