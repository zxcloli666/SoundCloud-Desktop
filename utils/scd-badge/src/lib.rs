mod driver;
#[cfg(any(target_os = "windows", test))]
mod glyphs;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod platform;
#[cfg(test)]
mod tests;
#[cfg(any(target_os = "linux", test))]
mod unity;
#[cfg(target_os = "windows")]
mod windows;

use std::sync::{Arc, Mutex, PoisonError};

use sc_app::Builder;
use sc_notify::{Badge, BadgeState};
use tokio::runtime::Handle;

use crate::driver::NoopDriver;

pub use crate::driver::BadgeDriver;
pub use crate::platform::MainThread;
pub use sc_notify::BadgeState as AppBadgeState;

const DEFAULT_PACKAGE: &str = "soundcloud-desktop";

enum Backend {
    System,
    Disabled,
    Custom(Box<dyn BadgeDriver>),
}

pub struct BadgeConfig {
    backend: Backend,
    package: String,
    main_thread: Option<MainThread>,
}

impl BadgeConfig {
    pub fn system() -> Self {
        Self {
            backend: Backend::System,
            package: DEFAULT_PACKAGE.to_owned(),
            main_thread: None,
        }
    }

    pub fn disabled() -> Self {
        Self {
            backend: Backend::Disabled,
            ..Self::system()
        }
    }

    pub fn custom(driver: Box<dyn BadgeDriver>) -> Self {
        Self {
            backend: Backend::Custom(driver),
            ..Self::system()
        }
    }

    pub fn with_package(mut self, package: impl Into<String>) -> Self {
        self.package = package.into();
        self
    }

    pub fn on_main_thread(
        &mut self,
        dispatch: impl Fn(Box<dyn FnOnce() + Send>) + Send + Sync + 'static,
    ) {
        self.main_thread = Some(Arc::new(dispatch));
    }
}

impl Default for BadgeConfig {
    fn default() -> Self {
        Self::system()
    }
}

struct Inner {
    driver: Box<dyn BadgeDriver>,
    disabled: bool,
    applied: Mutex<Option<BadgeState>>,
}

#[derive(Clone)]
pub struct BadgeHandle {
    inner: Arc<Inner>,
}

impl BadgeHandle {
    pub fn new(config: BadgeConfig, runtime: Handle) -> Self {
        let disabled = matches!(config.backend, Backend::Disabled);
        let driver: Box<dyn BadgeDriver> = match config.backend {
            Backend::System => platform::create_driver(config.package, config.main_thread, runtime),
            Backend::Disabled => Box::new(NoopDriver),
            Backend::Custom(driver) => driver,
        };
        Self {
            inner: Arc::new(Inner {
                driver,
                disabled,
                applied: Mutex::new(None),
            }),
        }
    }

    pub fn state(&self) -> BadgeState {
        self.inner
            .applied
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .unwrap_or(BadgeState::EMPTY)
    }

    pub fn clear(&self) {
        Badge::set(self, BadgeState::EMPTY);
    }

    pub fn reassert(&self) {
        if self.inner.disabled {
            return;
        }
        let current = *self
            .inner
            .applied
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(state) = current {
            self.inner.driver.apply(state);
        }
    }

    pub fn attach_window(&self, hwnd: isize) {
        if self.inner.disabled {
            return;
        }
        self.inner.driver.attach_window(hwnd);
    }

    pub fn shutdown(&self) {
        self.inner.driver.shutdown();
    }
}

impl Badge for BadgeHandle {
    fn set(&self, state: BadgeState) {
        if self.inner.disabled {
            return;
        }
        let mut applied = self
            .inner
            .applied
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if *applied == Some(state) {
            return;
        }
        *applied = Some(state);
        drop(applied);
        self.inner.driver.apply(state);
    }
}

pub fn register(app: &mut Builder, config: BadgeConfig) -> BadgeHandle {
    let handle = BadgeHandle::new(config, app.runtime().clone());
    app.provide(handle.clone());
    handle
}
