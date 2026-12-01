use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};

use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::error::WallpaperError;
use crate::service::WallpaperService;
use crate::storage::{is_desktop_wallpaper, shown_ext};
use crate::types::WallpaperState;

impl WallpaperService {
    pub(crate) async fn follow_desktop(
        &self,
        enabled: bool,
    ) -> Result<WallpaperState, WallpaperError> {
        if !enabled {
            self.desktop.update(|s| {
                if is_desktop_wallpaper(&s.background_image) {
                    s.background_image.clear();
                }
            });
            self.set_desktop_lost(false);
            self.publish_state();
            return Ok(self.state());
        }
        let before = self.desktop.get();
        let synced = self.read_and_cache_desktop().await;
        let Some(name) = synced else {
            {
                let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
                inner.desktop_available = false;
            }
            self.publish_state();
            return Err(WallpaperError::DesktopUnavailable);
        };
        {
            let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            inner.desktop_available = true;
            inner.desktop_lost = false;
        }
        let now = self.desktop.get();
        if now.background_image == before.background_image
            && now.wallpaper_rotation == before.wallpaper_rotation
        {
            self.desktop.update(|s| {
                s.wallpaper_rotation = false;
                s.background_image = name;
            });
        }
        self.desktop_epoch.fetch_add(1, Ordering::Relaxed);
        self.wake_desktop.notify_one();
        self.publish_state();
        Ok(self.state())
    }

    pub(super) fn set_desktop_lost(&self, lost: bool) {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        inner.desktop_lost = lost;
    }

    async fn read_and_cache_desktop(&self) -> Option<String> {
        let formats = self.reader.formats();
        if formats.is_empty() {
            return None;
        }
        let source = self.reader.current().await?;
        let storage = Arc::clone(&self.storage);
        self.runtime
            .spawn_blocking(move || storage.cache_desktop(&source, formats))
            .await
            .ok()
            .flatten()
    }

    async fn sync_desktop_once(&self) {
        let synced = self.read_and_cache_desktop().await;
        match synced {
            Some(name) => {
                {
                    let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
                    inner.desktop_available = true;
                    inner.desktop_lost = false;
                }
                let needs_update = self.desktop.read(|s| {
                    is_desktop_wallpaper(&s.background_image) && s.background_image != name
                });
                if needs_update {
                    self.desktop.update(|s| {
                        if is_desktop_wallpaper(&s.background_image) {
                            s.background_image = name;
                        }
                    });
                }
            }
            None => {
                let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
                inner.desktop_available = false;
                inner.desktop_lost = true;
            }
        }
        self.publish_state();
    }

    pub(super) fn spawn_desktop_follow(self: &Arc<Self>) -> JoinHandle<()> {
        let service = Arc::clone(self);
        let mut stop = self.stop.subscribe();
        self.runtime.spawn(async move {
            let initial_following = service
                .desktop
                .read(|s| is_desktop_wallpaper(&s.background_image));
            if !service.reader.formats().is_empty()
                && !initial_following
                && service.window.get().visible
            {
                let found =
                    service.reader.current().await.is_some_and(|source| {
                        shown_ext(&source, service.reader.formats()).is_some()
                    });
                {
                    let mut inner = service.inner.lock().unwrap_or_else(PoisonError::into_inner);
                    inner.desktop_available = found;
                }
                service.publish_state();
            }

            let mut last_epoch = service.desktop_epoch.load(Ordering::Relaxed);
            loop {
                if *stop.borrow() {
                    return;
                }
                let following = service
                    .desktop
                    .read(|s| is_desktop_wallpaper(&s.background_image));
                let visible = service.window.get().visible;
                if !following || !visible {
                    tokio::select! {
                        _ = stop.changed() => return,
                        () = service.wake_desktop.notified() => {}
                    }
                    continue;
                }
                let epoch = service.desktop_epoch.load(Ordering::Relaxed);
                let synced_fresh = epoch != last_epoch;
                last_epoch = epoch;
                if !synced_fresh {
                    service.sync_desktop_once().await;
                }

                let deadline = Instant::now() + service.poll_interval;
                loop {
                    tokio::select! {
                        _ = stop.changed() => return,
                        () = tokio::time::sleep_until(deadline) => break,
                        () = service.wake_desktop.notified() => {
                            let still_following = service
                                .desktop
                                .read(|s| is_desktop_wallpaper(&s.background_image));
                            let still_visible = service.window.get().visible;
                            let next_epoch = service.desktop_epoch.load(Ordering::Relaxed);
                            if !still_following || !still_visible || next_epoch != last_epoch {
                                break;
                            }
                        }
                    }
                }
            }
        })
    }
}
