mod audio;
mod driver;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod macos_banner;
#[cfg(any(target_os = "linux", test))]
mod markup;
mod platform;
pub mod sound;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_clicks;
#[cfg(any(target_os = "windows", test))]
mod toast_xml;
#[cfg(target_os = "windows")]
mod windows;

use std::sync::{Arc, PoisonError, RwLock};

use sc_app::Builder;
use sc_notify::{Alert, ClickHandler, Notifier};
use tokio::runtime::Handle;

use crate::driver::{ClickCallback, NoopDriver};

pub use crate::driver::{NotifyDriver, NotifyStatus, PreparedAlert};
pub use crate::platform::MainThread;
pub use sc_notify::{Alert as NotifyAlert, SoundKind};

const DEFAULT_APP_ID: &str = "com.soundcloud.desktop";
const DEFAULT_APP_NAME: &str = "SoundCloud Desktop";
const DEFAULT_PACKAGE: &str = "soundcloud-desktop";

enum Backend {
    System,
    Disabled,
    Custom(Box<dyn NotifyDriver>),
}

pub struct NotifyConfig {
    backend: Backend,
    app_id: String,
    app_name: String,
    package: String,
    main_thread: Option<MainThread>,
}

impl NotifyConfig {
    pub fn system() -> Self {
        Self {
            backend: Backend::System,
            app_id: DEFAULT_APP_ID.to_owned(),
            app_name: DEFAULT_APP_NAME.to_owned(),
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

    pub fn custom(driver: Box<dyn NotifyDriver>) -> Self {
        Self {
            backend: Backend::Custom(driver),
            ..Self::system()
        }
    }

    pub fn with_app_id(mut self, app_id: impl Into<String>) -> Self {
        self.app_id = app_id.into();
        self
    }

    pub fn with_app_name(mut self, app_name: impl Into<String>) -> Self {
        self.app_name = app_name.into();
        self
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

impl Default for NotifyConfig {
    fn default() -> Self {
        Self::system()
    }
}

struct Inner {
    driver: Box<dyn NotifyDriver>,
    app_name: String,
    disabled: bool,
    system_audio: bool,
    on_click: Arc<RwLock<Vec<ClickHandler>>>,
}

fn dispatch_click(handlers: &RwLock<Vec<ClickHandler>>, id: &str) {
    let current = handlers
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    for handler in current {
        handler(id);
    }
}

#[derive(Clone)]
pub struct NotifyHandle {
    inner: Arc<Inner>,
}

impl NotifyHandle {
    pub fn new(config: NotifyConfig, runtime: Handle) -> Self {
        let on_click: Arc<RwLock<Vec<ClickHandler>>> = Arc::new(RwLock::new(Vec::new()));
        let disabled = matches!(config.backend, Backend::Disabled);
        let system_audio = matches!(config.backend, Backend::System);
        let callback: ClickCallback = {
            let handlers = Arc::clone(&on_click);
            Arc::new(move |id| dispatch_click(&handlers, id))
        };
        let app_name = config.app_name;
        let driver = match config.backend {
            Backend::System => platform::create_driver(
                config.app_id,
                app_name.clone(),
                config.package,
                config.main_thread,
                runtime,
                callback,
            ),
            Backend::Disabled => Box::new(NoopDriver::disabled()),
            Backend::Custom(driver) => driver,
        };
        Self {
            inner: Arc::new(Inner {
                driver,
                app_name,
                disabled,
                system_audio,
                on_click,
            }),
        }
    }

    pub fn status(&self) -> NotifyStatus {
        self.inner.driver.status()
    }

    pub fn shutdown(&self) {
        self.inner.driver.shutdown();
    }
}

impl Notifier for NotifyHandle {
    fn show(&self, alert: Alert) {
        if self.inner.disabled {
            return;
        }
        let prepared = PreparedAlert::from_alert(alert, &self.inner.app_name);
        self.inner.driver.show(&prepared);
    }

    fn on_click(&self, handler: ClickHandler) {
        if self.inner.disabled {
            return;
        }
        self.inner
            .on_click
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .push(handler);
    }

    fn clicked(&self, id: &str) {
        if self.inner.disabled {
            return;
        }
        dispatch_click(&self.inner.on_click, id);
    }

    fn play_sound(&self, sound: SoundKind) {
        if self.inner.disabled || !self.inner.system_audio {
            return;
        }
        crate::audio::play(sound);
    }
}

pub fn register(app: &mut Builder, config: NotifyConfig) -> NotifyHandle {
    let handle = NotifyHandle::new(config, app.runtime().clone());
    app.provide(handle.clone());
    handle
}
