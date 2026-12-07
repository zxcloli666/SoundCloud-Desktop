mod config;
mod error;
mod handle;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(target_os = "linux", test))]
mod parse;
mod reader;
mod rotation;
mod rpc;
mod search;
mod service;
mod storage;
mod types;
#[cfg(windows)]
mod windows;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use sc_app::Builder;
use sc_net::Net;
use scd_settings::{DesktopSettingsHandle, WallpaperRotationOrder};

use crate::service::WallpaperService;
use crate::storage::WallpaperStorage;

pub use crate::config::WallpaperConfig;
pub use crate::error::WallpaperError;
pub use crate::handle::WallpaperHandle;
pub use crate::reader::{DesktopReader, Reading};
pub use crate::rotation::pick_next;
pub use crate::rpc::{
    WallpaperApiKeyArgs, WallpaperDesktopArgs, WallpaperDownloadArgs, WallpaperNameArgs,
    WallpaperPickArgs, WallpaperRotationArgs, WallpaperSearchArgs,
};
pub use crate::search::proxied_thumb_url;
pub use crate::storage::{
    DESKTOP_PREFIX, MAX_WALLPAPER_BYTES, MEDIA_ROUTE, WALLPAPER_EXTENSIONS, is_desktop_wallpaper,
    media_url,
};
pub use crate::types::{
    SearchError, SearchStatus, WALLPAPER_COLORS, WallpaperCategory, WallpaperHit, WallpaperItem,
    WallpaperSearchQuery, WallpaperSearchState, WallpaperSource, WallpaperSourceCaps,
    WallpaperState,
};

pub const STATE_KEY: &str = "wallpaper.state";
pub const LIST_KEY: &str = "wallpaper.list";
pub const CURRENT_SEARCH_KEY: &str = "wallpaper.search";
pub const SEARCH_FAMILY: &str = "wallpaper_search:";

const WALLPAPERS_DIR: &str = "wallpapers";

pub fn register(
    app: &mut Builder,
    config: WallpaperConfig,
    net: Net,
    desktop: DesktopSettingsHandle,
) -> WallpaperHandle {
    let dir = app.config().cache_dir.join(WALLPAPERS_DIR);
    let storage = WallpaperStorage::new(dir);
    let (reader, poll_interval) = config.into_reader();

    let state_slice = app.slice(
        STATE_KEY,
        WallpaperState {
            name: None,
            url: None,
            opacity: 0.15,
            dim: 0.0,
            blur: 0,
            following_desktop: false,
            desktop_available: false,
            desktop_probing: false,
            desktop_lost: false,
            rotation: false,
            rotation_names: Vec::new(),
            rotation_minutes: 15,
            rotation_order: WallpaperRotationOrder::Sequence,
            wallhaven_key_set: false,
        },
    );
    let list_slice = app.slice(LIST_KEY, Vec::<WallpaperItem>::new());
    let current_search_slice = app.slice(CURRENT_SEARCH_KEY, None::<WallpaperSearchState>);
    let search_family = app.family::<WallpaperSearchState>(SEARCH_FAMILY);

    let service = WallpaperService::new(
        storage,
        reader,
        net,
        desktop,
        app.ports().picker.clone(),
        app.runtime().clone(),
        app.window().clone(),
        state_slice,
        list_slice,
        current_search_slice,
        search_family,
        poll_interval,
    );
    service.start(app);

    let route_storage = Arc::clone(service.storage());
    app.route(MEDIA_ROUTE, move |_, request| {
        let storage = Arc::clone(&route_storage);
        async move { storage.serve_media(&request).await }
    });

    let handle = WallpaperHandle::new(service);
    app.provide(handle.clone());
    rpc::register_methods(app);
    handle
}
