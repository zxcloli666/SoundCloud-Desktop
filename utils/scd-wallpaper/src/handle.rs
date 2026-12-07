use std::path::PathBuf;
use std::sync::Arc;

use sc_app::{Family, PickText, Slice};

use crate::error::WallpaperError;
use crate::service::WallpaperService;
use crate::types::{WallpaperItem, WallpaperSearchQuery, WallpaperSearchState, WallpaperState};

#[derive(Clone)]
pub struct WallpaperHandle {
    service: Arc<WallpaperService>,
}

impl WallpaperHandle {
    pub(crate) fn new(service: Arc<WallpaperService>) -> Self {
        Self { service }
    }

    pub fn state(&self) -> WallpaperState {
        self.service.state()
    }

    pub fn list(&self) -> Vec<WallpaperItem> {
        self.service.list()
    }

    pub fn state_slice(&self) -> &Slice<WallpaperState> {
        self.service.state_slice()
    }

    pub fn list_slice(&self) -> &Slice<Vec<WallpaperItem>> {
        self.service.list_slice()
    }

    pub fn search_family(&self) -> &Family<WallpaperSearchState> {
        self.service.search_family()
    }

    pub fn current_search_slice(&self) -> &Slice<Option<WallpaperSearchState>> {
        self.service.current_search_slice()
    }

    pub fn current_search(&self) -> Option<WallpaperSearchState> {
        self.service.current_search()
    }

    pub fn dir(&self) -> PathBuf {
        self.service.storage().dir().to_path_buf()
    }

    pub async fn pick(&self, text: PickText) -> Result<Option<WallpaperItem>, WallpaperError> {
        self.service.pick(text).await
    }

    pub async fn add_from_path(
        &self,
        path: impl Into<PathBuf>,
    ) -> Result<WallpaperItem, WallpaperError> {
        self.service.add_from_path(path.into()).await
    }

    pub async fn download(&self, url: &str) -> Result<WallpaperItem, WallpaperError> {
        self.service.download(url).await
    }

    pub async fn delete(&self, name: &str) -> Result<WallpaperState, WallpaperError> {
        self.service.delete(name).await
    }

    pub fn select(&self, name: &str) -> Result<WallpaperState, WallpaperError> {
        self.service.select(name)
    }

    pub fn clear(&self) -> WallpaperState {
        self.service.clear()
    }

    pub fn toggle_rotation_item(&self, name: &str) -> Result<WallpaperState, WallpaperError> {
        self.service.toggle_rotation_item(name)
    }

    pub fn set_rotation(&self, enabled: bool) -> WallpaperState {
        self.service.set_rotation(enabled)
    }

    pub fn advance_slideshow(&self) -> WallpaperState {
        self.service.advance_slideshow()
    }

    pub async fn follow_desktop(&self, enabled: bool) -> Result<WallpaperState, WallpaperError> {
        self.service.follow_desktop(enabled).await
    }

    pub async fn probe_desktop(&self) -> WallpaperState {
        self.service.probe_desktop().await
    }

    pub async fn search(
        &self,
        query: WallpaperSearchQuery,
        cursor: Option<String>,
        append: bool,
    ) -> Result<WallpaperSearchState, WallpaperError> {
        self.service.search(query, cursor, append).await
    }

    pub fn set_api_key(&self, key: &str) -> Result<WallpaperState, WallpaperError> {
        self.service.set_api_key(key)
    }

    pub fn shutdown(&self) {
        self.service.shutdown();
    }
}
