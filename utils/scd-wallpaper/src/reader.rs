use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;

pub type MainThread = Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;
pub type Reading = Pin<Box<dyn Future<Output = Option<PathBuf>> + Send>>;

pub trait DesktopReader: Send + Sync {
    fn current(&self) -> Reading;
    fn formats(&self) -> &'static [&'static str];
}

pub struct DisabledReader;

impl DesktopReader for DisabledReader {
    fn current(&self) -> Reading {
        Box::pin(async { None })
    }

    fn formats(&self) -> &'static [&'static str] {
        &[]
    }
}

pub(crate) fn system_reader(main_thread: Option<MainThread>) -> Box<dyn DesktopReader> {
    #[cfg(target_os = "macos")]
    {
        crate::macos::create(main_thread)
    }
    #[cfg(windows)]
    {
        let _ = main_thread;
        crate::windows::create()
    }
    #[cfg(target_os = "linux")]
    {
        let _ = main_thread;
        crate::linux::create()
    }
    #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
    {
        let _ = main_thread;
        Box::new(DisabledReader)
    }
}
