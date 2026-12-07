use std::sync::{Arc, mpsc};
use std::time::Duration;

use sc_app::{PortError, Window as WindowPort};
use scd_dialogs::WindowRunner;
use tao::event_loop::EventLoopProxy;

use crate::UserEvent;

const WAIT: Duration = Duration::from_secs(5);

pub enum WindowCmd {
    Minimize(mpsc::Sender<Result<(), PortError>>),
    ToggleMaximize(mpsc::Sender<Result<(), PortError>>),
    Close(mpsc::Sender<Result<(), PortError>>),
    StartDrag(mpsc::Sender<Result<(), PortError>>),
    SetFullscreen(bool, mpsc::Sender<Result<(), PortError>>),
    IsFullscreen(mpsc::Sender<Result<bool, PortError>>),
}

pub struct MainWindowPort {
    proxy: EventLoopProxy<UserEvent>,
}

impl MainWindowPort {
    pub fn new(proxy: EventLoopProxy<UserEvent>) -> Self {
        Self { proxy }
    }

    pub fn dialog_runner(&self) -> WindowRunner {
        let proxy = self.proxy.clone();
        Arc::new(move |op| {
            proxy
                .send_event(UserEvent::DialogParent(op))
                .map_err(|error| error.to_string())
        })
    }

    fn send_cmd<T>(
        &self,
        build: impl FnOnce(mpsc::Sender<Result<T, PortError>>) -> WindowCmd,
    ) -> Result<T, PortError> {
        let (tx, rx) = mpsc::channel();
        self.proxy
            .send_event(UserEvent::WindowCmd(build(tx)))
            .map_err(|error| PortError::new(error.to_string()))?;
        rx.recv_timeout(WAIT)
            .map_err(|_| PortError::new("the window did not answer"))?
    }
}

impl WindowPort for MainWindowPort {
    fn minimize(&self) -> Result<(), PortError> {
        self.send_cmd(WindowCmd::Minimize)
    }

    fn toggle_maximize(&self) -> Result<(), PortError> {
        self.send_cmd(WindowCmd::ToggleMaximize)
    }

    fn close(&self) -> Result<(), PortError> {
        self.send_cmd(WindowCmd::Close)
    }

    fn start_drag(&self) -> Result<(), PortError> {
        self.send_cmd(WindowCmd::StartDrag)
    }

    fn set_fullscreen(&self, fullscreen: bool) -> Result<(), PortError> {
        self.send_cmd(|tx| WindowCmd::SetFullscreen(fullscreen, tx))
    }

    fn is_fullscreen(&self) -> Result<bool, PortError> {
        self.send_cmd(WindowCmd::IsFullscreen)
    }
}
