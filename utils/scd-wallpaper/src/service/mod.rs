mod bus;
mod desktop;
mod files;
mod search;
mod slideshow;

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::{Builder, Family, FilePicker, Slice, WindowState};
use sc_net::Net;
use scd_settings::{DesktopSettings, DesktopSettingsHandle};
use tokio::runtime::Handle;
use tokio::sync::{Notify, watch};
use tokio::task::JoinHandle;

use crate::error::WallpaperError;
use crate::reader::DesktopReader;
use crate::search::RelayClient;
use crate::storage::{WallpaperStorage, is_desktop_wallpaper, media_url};
use crate::types::{WallpaperItem, WallpaperSearchState, WallpaperState};

pub(super) struct RuntimeState {
    pub desktop_available: bool,
    pub desktop_probing: bool,
    pub desktop_probed: bool,
    pub desktop_lost: bool,
    pub active_search_turn: u64,
    pub search_gen: HashMap<String, u64>,
    pub search_order: VecDeque<String>,
}

pub(crate) struct WallpaperService {
    pub(super) storage: Arc<WallpaperStorage>,
    pub(super) reader: Arc<dyn DesktopReader>,
    pub(super) relay: Arc<RelayClient>,
    pub(super) desktop: DesktopSettingsHandle,
    pub(super) picker: Arc<dyn FilePicker>,
    pub(super) runtime: Handle,
    pub(super) window: Slice<WindowState>,
    pub(super) state_slice: Slice<WallpaperState>,
    pub(super) list_slice: Slice<Vec<WallpaperItem>>,
    pub(super) current_search_slice: Slice<Option<WallpaperSearchState>>,
    pub(super) search_family: Family<WallpaperSearchState>,
    pub(super) poll_interval: Duration,
    pub(super) inner: Mutex<RuntimeState>,
    pub(super) wake_desktop: Arc<Notify>,
    pub(super) wake_slideshow: Arc<Notify>,
    pub(super) desktop_epoch: AtomicU64,
    pub(super) stop: watch::Sender<bool>,
    tasks: Mutex<Vec<JoinHandle<()>>>,
}

impl WallpaperService {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        storage: WallpaperStorage,
        reader: Box<dyn DesktopReader>,
        net: Net,
        desktop: DesktopSettingsHandle,
        picker: Arc<dyn FilePicker>,
        runtime: Handle,
        window: Slice<WindowState>,
        state_slice: Slice<WallpaperState>,
        list_slice: Slice<Vec<WallpaperItem>>,
        current_search_slice: Slice<Option<WallpaperSearchState>>,
        search_family: Family<WallpaperSearchState>,
        poll_interval: Duration,
    ) -> Arc<Self> {
        let (stop, _) = watch::channel(false);
        let service = Arc::new(Self {
            storage: Arc::new(storage),
            reader: Arc::from(reader),
            relay: Arc::new(RelayClient::new(net)),
            desktop,
            picker,
            runtime,
            window,
            state_slice,
            list_slice,
            current_search_slice,
            search_family,
            poll_interval,
            inner: Mutex::new(RuntimeState {
                desktop_available: false,
                desktop_probing: false,
                desktop_probed: false,
                desktop_lost: false,
                active_search_turn: 0,
                search_gen: HashMap::new(),
                search_order: VecDeque::new(),
            }),
            wake_desktop: Arc::new(Notify::new()),
            wake_slideshow: Arc::new(Notify::new()),
            desktop_epoch: AtomicU64::new(0),
            stop,
            tasks: Mutex::new(Vec::new()),
        });
        service.refresh_list();
        service.reconcile_rotation();
        service.publish_state();
        service
    }

    pub(crate) fn start(self: &Arc<Self>, app: &Builder) {
        let mut tasks = self.tasks.lock().unwrap_or_else(PoisonError::into_inner);
        tasks.push(self.spawn_bus(app));
        tasks.push(self.spawn_desktop_follow());
        tasks.push(self.spawn_slideshow());
    }

    pub(crate) fn shutdown(&self) {
        self.stop.send_replace(true);
        self.wake_desktop.notify_one();
        self.wake_slideshow.notify_one();
        let handles =
            std::mem::take(&mut *self.tasks.lock().unwrap_or_else(PoisonError::into_inner));
        for handle in handles {
            handle.abort();
        }
    }

    pub(crate) fn storage(&self) -> &Arc<WallpaperStorage> {
        &self.storage
    }

    pub(crate) fn state(&self) -> WallpaperState {
        self.state_slice.get()
    }

    pub(crate) fn list(&self) -> Vec<WallpaperItem> {
        self.list_slice.get()
    }

    pub(crate) fn state_slice(&self) -> &Slice<WallpaperState> {
        &self.state_slice
    }

    pub(crate) fn list_slice(&self) -> &Slice<Vec<WallpaperItem>> {
        &self.list_slice
    }

    pub(crate) fn search_family(&self) -> &Family<WallpaperSearchState> {
        &self.search_family
    }

    pub(crate) fn current_search_slice(&self) -> &Slice<Option<WallpaperSearchState>> {
        &self.current_search_slice
    }

    pub(crate) fn current_search(&self) -> Option<WallpaperSearchState> {
        self.current_search_slice.get()
    }

    pub(crate) fn set_api_key(&self, key: &str) -> Result<WallpaperState, WallpaperError> {
        self.desktop
            .set_wallhaven_api_key(key)
            .map_err(WallpaperError::Keychain)?;
        self.publish_state();
        self.sync_current_search_key(!key.trim().is_empty());
        Ok(self.state())
    }

    pub(super) fn refresh_list(&self) {
        let items = self.storage.list();
        if self.list_slice.get() != items {
            self.list_slice.set(items);
        }
    }

    pub(super) fn publish_state(&self) {
        let next = self.desktop.read(|s| self.build_state(s));
        if self.state_slice.get() != next {
            self.state_slice.set(next);
        }
    }

    fn build_state(&self, settings: &DesktopSettings) -> WallpaperState {
        let inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let raw_name = settings.background_image.trim();
        let name = (!raw_name.is_empty()).then(|| raw_name.to_owned());
        let following_desktop = name.as_deref().is_some_and(is_desktop_wallpaper);
        let url = name
            .as_deref()
            .filter(|n| self.storage.exists(n))
            .map(media_url);
        WallpaperState {
            name,
            url,
            opacity: settings.background_opacity,
            dim: settings.background_dim,
            blur: settings.background_blur,
            following_desktop,
            desktop_available: inner.desktop_available,
            desktop_probing: inner.desktop_probing,
            desktop_lost: following_desktop && inner.desktop_lost,
            rotation: settings.wallpaper_rotation,
            rotation_names: settings.wallpaper_rotation_names.clone(),
            rotation_minutes: settings.wallpaper_rotation_minutes,
            rotation_order: settings.wallpaper_rotation_order,
            wallhaven_key_set: settings.wallhaven_api_key_set,
        }
    }
}
