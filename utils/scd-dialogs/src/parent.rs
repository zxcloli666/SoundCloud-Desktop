use std::sync::Arc;
#[cfg(any(target_os = "linux", target_os = "windows", test))]
use std::time::Duration;

use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawDisplayHandle,
    RawWindowHandle, WindowHandle,
};
#[cfg(any(target_os = "linux", target_os = "windows", test))]
use tokio::sync::oneshot;

#[cfg(any(target_os = "linux", target_os = "windows", test))]
const PARENT_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy)]
pub struct RawParent {
    window: RawWindowHandle,
    display: RawDisplayHandle,
}

unsafe impl Send for RawParent {}
unsafe impl Sync for RawParent {}

impl RawParent {
    pub fn from_window<W: HasWindowHandle + HasDisplayHandle + ?Sized>(window: &W) -> Option<Self> {
        let win = window.window_handle().ok()?.as_raw();
        let display = window.display_handle().ok()?.as_raw();
        Some(Self {
            window: win,
            display,
        })
    }
}

impl HasWindowHandle for RawParent {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        Ok(unsafe { WindowHandle::borrow_raw(self.window) })
    }
}

impl HasDisplayHandle for RawParent {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(unsafe { DisplayHandle::borrow_raw(self.display) })
    }
}

pub type WindowRunner =
    Arc<dyn Fn(Box<dyn FnOnce(Option<RawParent>) + Send>) -> Result<(), String> + Send + Sync>;

#[cfg(any(target_os = "linux", target_os = "windows", test))]
pub(crate) async fn resolve_parent(runner: Option<&WindowRunner>) -> Option<RawParent> {
    let runner = runner?;
    let (tx, rx) = oneshot::channel();
    if let Err(error) = runner(Box::new(move |parent| {
        let _ = tx.send(parent);
    })) {
        tracing::warn!(%error, "failed to resolve parent window handle");
        return None;
    }
    match tokio::time::timeout(PARENT_TIMEOUT, rx).await {
        Ok(Ok(parent)) => parent,
        Ok(Err(_)) => None,
        Err(_) => {
            tracing::warn!("timed out waiting for parent window handle");
            None
        }
    }
}
