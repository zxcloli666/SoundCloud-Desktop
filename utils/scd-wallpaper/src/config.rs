use std::sync::Arc;
use std::time::Duration;

use crate::reader::{DesktopReader, DisabledReader, MainThread, system_reader};

const DEFAULT_POLL_INTERVAL: Duration = Duration::from_secs(5);

enum Backend {
    System,
    Disabled,
    Custom(Box<dyn DesktopReader>),
}

pub struct WallpaperConfig {
    backend: Backend,
    main_thread: Option<MainThread>,
    pub(crate) poll_interval: Duration,
}

impl WallpaperConfig {
    pub fn system() -> Self {
        Self {
            backend: Backend::System,
            main_thread: None,
            poll_interval: DEFAULT_POLL_INTERVAL,
        }
    }

    pub fn disabled() -> Self {
        Self {
            backend: Backend::Disabled,
            ..Self::system()
        }
    }

    pub fn custom(reader: Box<dyn DesktopReader>) -> Self {
        Self {
            backend: Backend::Custom(reader),
            ..Self::system()
        }
    }

    pub fn on_main_thread(
        &mut self,
        dispatch: impl Fn(Box<dyn FnOnce() + Send>) + Send + Sync + 'static,
    ) {
        self.main_thread = Some(Arc::new(dispatch));
    }

    pub fn with_poll_interval(mut self, interval: Duration) -> Self {
        self.poll_interval = interval;
        self
    }

    pub(crate) fn into_reader(self) -> (Box<dyn DesktopReader>, Duration) {
        let reader = match self.backend {
            Backend::System => system_reader(self.main_thread),
            Backend::Disabled => Box::new(DisabledReader),
            Backend::Custom(reader) => reader,
        };
        (reader, self.poll_interval)
    }
}

impl Default for WallpaperConfig {
    fn default() -> Self {
        Self::system()
    }
}
