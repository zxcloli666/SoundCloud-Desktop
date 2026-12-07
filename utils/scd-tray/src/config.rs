use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;

use tokio::sync::mpsc;

use crate::action::{ClosePreference, ClosePromptAction, LeftClickAction};
use crate::driver::{RawTrayEvent, TrayDriver};
use crate::icon::TrayIconImage;
use crate::manager::AvailabilityCallback;
use crate::menu::MenuState;
use crate::platform::MainThread;

const DEFAULT_TOOLTIP: &str = "SoundCloud Desktop";

pub type CloseSaveFuture = Pin<Box<dyn Future<Output = Result<(), String>> + Send>>;
pub type CloseSaveCallback = Arc<dyn Fn(ClosePromptAction) -> CloseSaveFuture + Send + Sync>;

pub(crate) enum Backend {
    System,
    Disabled,
    Custom {
        driver: Box<dyn TrayDriver>,
        events: Option<mpsc::UnboundedReceiver<RawTrayEvent>>,
    },
}

pub struct TrayConfig {
    pub(crate) backend: Backend,
    pub(crate) main_thread: Option<MainThread>,
    pub(crate) tooltip: String,
    pub(crate) icon: Option<TrayIconImage>,
    pub(crate) left_click: LeftClickAction,
    pub(crate) close_preference: ClosePreference,
    pub(crate) initial_menu: MenuState,
    pub(crate) data_dir: Option<PathBuf>,
    pub(crate) on_availability: Option<AvailabilityCallback>,
    pub(crate) on_close_save: Option<CloseSaveCallback>,
}

impl TrayConfig {
    pub fn system() -> Self {
        Self {
            backend: Backend::System,
            main_thread: None,
            tooltip: DEFAULT_TOOLTIP.to_owned(),
            icon: None,
            left_click: LeftClickAction::default(),
            close_preference: ClosePreference::default(),
            initial_menu: MenuState::default(),
            data_dir: None,
            on_availability: None,
            on_close_save: None,
        }
    }

    pub fn disabled() -> Self {
        Self {
            backend: Backend::Disabled,
            ..Self::system()
        }
    }

    pub fn custom(
        driver: Box<dyn TrayDriver>,
        events: Option<mpsc::UnboundedReceiver<RawTrayEvent>>,
    ) -> Self {
        Self {
            backend: Backend::Custom { driver, events },
            ..Self::system()
        }
    }

    pub fn on_main_thread(
        &mut self,
        dispatch: impl Fn(Box<dyn FnOnce() + Send>) + Send + Sync + 'static,
    ) {
        self.main_thread = Some(Arc::new(dispatch));
    }

    pub fn with_initial_menu(mut self, menu: MenuState) -> Self {
        self.initial_menu = menu;
        self
    }

    pub fn with_close_preference(mut self, preference: ClosePreference) -> Self {
        self.close_preference = preference;
        self
    }

    pub fn with_left_click(mut self, action: LeftClickAction) -> Self {
        self.left_click = action;
        self
    }

    pub fn with_icon(mut self, icon: TrayIconImage) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = tooltip.into();
        self
    }

    pub fn with_data_dir(mut self, data_dir: PathBuf) -> Self {
        self.data_dir = Some(data_dir);
        self
    }

    pub fn on_availability(mut self, callback: impl Fn(bool) + Send + Sync + 'static) -> Self {
        self.on_availability = Some(Arc::new(callback));
        self
    }

    pub fn on_close_save<F, Fut>(mut self, callback: F) -> Self
    where
        F: Fn(ClosePromptAction) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), String>> + Send + 'static,
    {
        self.on_close_save = Some(Arc::new(move |action| Box::pin(callback(action))));
        self
    }
}

impl Default for TrayConfig {
    fn default() -> Self {
        Self::system()
    }
}
