use std::path::PathBuf;
use std::sync::Arc;

use sc_app::{FileFilter, OpenSpec, PickKind, PickText};

use crate::error::WallpaperError;
use crate::service::WallpaperService;
use crate::storage::{WALLPAPER_EXTENSIONS, is_desktop_wallpaper, is_safe_name};
use crate::types::{WallpaperItem, WallpaperState};

impl WallpaperService {
    pub(crate) async fn pick(
        &self,
        text: PickText,
    ) -> Result<Option<WallpaperItem>, WallpaperError> {
        let spec = OpenSpec {
            kind: PickKind::File,
            title: text.title,
            filter: Some(FileFilter::new(text.label, &WALLPAPER_EXTENSIONS)),
            directory: None,
        };
        let paths = self.picker.open(spec).await.map_err(WallpaperError::Pick)?;
        let Some(path) = paths.into_iter().next() else {
            return Ok(None);
        };
        self.add_from_path(path).await.map(Some)
    }

    pub(crate) async fn add_from_path(
        &self,
        path: PathBuf,
    ) -> Result<WallpaperItem, WallpaperError> {
        let storage = Arc::clone(&self.storage);
        let item = self
            .runtime
            .spawn_blocking(move || storage.copy_local(&path))
            .await
            .map_err(|error| WallpaperError::Io(error.to_string()))??;
        self.refresh_list();
        self.adopt(&item.name);
        self.publish_state();
        Ok(item)
    }

    pub(crate) async fn download(&self, url: &str) -> Result<WallpaperItem, WallpaperError> {
        let bytes = self.relay.download(url).await?;
        let storage = Arc::clone(&self.storage);
        let owned_url = url.to_owned();
        let item = self
            .runtime
            .spawn_blocking(move || storage.save_downloaded(&bytes, &owned_url))
            .await
            .map_err(|error| WallpaperError::Io(error.to_string()))??;
        self.refresh_list();
        self.adopt(&item.name);
        self.publish_state();
        Ok(item)
    }

    pub(crate) async fn delete(&self, name: &str) -> Result<WallpaperState, WallpaperError> {
        let storage = Arc::clone(&self.storage);
        let owned = name.to_owned();
        self.runtime
            .spawn_blocking(move || storage.delete(&owned))
            .await
            .map_err(|error| WallpaperError::Io(error.to_string()))??;
        self.refresh_list();
        self.desktop.update(|s| {
            s.wallpaper_rotation_names.retain(|n| n != name);
            if s.background_image == name {
                s.background_image = s
                    .wallpaper_rotation_names
                    .first()
                    .cloned()
                    .unwrap_or_default();
            }
        });
        self.publish_state();
        Ok(self.state())
    }

    pub(crate) fn select(&self, name: &str) -> Result<WallpaperState, WallpaperError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Ok(self.clear());
        }
        if !is_safe_name(trimmed) || is_desktop_wallpaper(trimmed) {
            return Err(WallpaperError::InvalidName);
        }
        if !self.storage.exists(trimmed) {
            return Err(WallpaperError::NotFound);
        }
        self.desktop.update(|s| {
            s.background_image = trimmed.to_owned();
            if s.wallpaper_rotation && !s.wallpaper_rotation_names.iter().any(|n| n == trimmed) {
                s.wallpaper_rotation_names.push(trimmed.to_owned());
            }
        });
        self.set_desktop_lost(false);
        self.publish_state();
        Ok(self.state())
    }

    pub(crate) fn clear(&self) -> WallpaperState {
        self.desktop.update(|s| {
            s.wallpaper_rotation = false;
            s.background_image.clear();
        });
        self.set_desktop_lost(false);
        self.publish_state();
        self.state()
    }

    fn adopt(&self, name: &str) {
        self.desktop.update(|s| {
            if s.wallpaper_rotation && !s.wallpaper_rotation_names.iter().any(|n| n == name) {
                s.wallpaper_rotation_names.push(name.to_owned());
            }
            s.background_image = name.to_owned();
        });
        self.set_desktop_lost(false);
    }
}
