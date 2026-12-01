use std::sync::Arc;

use tokio::runtime::Handle;

use crate::driver::BadgeDriver;

pub type MainThread = Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;

pub(crate) fn create_driver(
    package: String,
    main_thread: Option<MainThread>,
    runtime: Handle,
) -> Box<dyn BadgeDriver> {
    #[cfg(target_os = "macos")]
    {
        let _ = (package, runtime);
        crate::macos::create(main_thread)
    }
    #[cfg(target_os = "windows")]
    {
        let _ = (package, runtime);
        crate::windows::create(main_thread)
    }
    #[cfg(target_os = "linux")]
    {
        let _ = main_thread;
        crate::linux::create(package, runtime)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = (package, main_thread, runtime);
        Box::new(crate::driver::NoopDriver)
    }
}
