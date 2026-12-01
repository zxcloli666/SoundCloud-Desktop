use std::sync::Arc;

use tokio::runtime::Handle;

use crate::driver::{ClickCallback, NotifyDriver};

pub type MainThread = Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;

pub(crate) fn create_driver(
    app_id: String,
    app_name: String,
    package: String,
    main_thread: Option<MainThread>,
    runtime: Handle,
    on_click: ClickCallback,
) -> Box<dyn NotifyDriver> {
    #[cfg(target_os = "macos")]
    {
        let _ = (app_id, app_name, package, runtime);
        crate::macos::create(main_thread, on_click)
    }
    #[cfg(target_os = "windows")]
    {
        let _ = (app_name, package, main_thread, runtime);
        crate::windows::create(app_id, on_click)
    }
    #[cfg(target_os = "linux")]
    {
        let _ = (app_id, main_thread);
        crate::linux::create(app_name, package, runtime, on_click)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = (app_id, app_name, package, main_thread, runtime, on_click);
        Box::new(crate::driver::NoopDriver::unavailable(
            "notifications are not supported on this os",
        ))
    }
}
