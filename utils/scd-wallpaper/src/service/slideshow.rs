use std::sync::Arc;
use std::time::Duration;

use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::error::WallpaperError;
use crate::rotation;
use crate::service::WallpaperService;
use crate::storage::{is_desktop_wallpaper, is_safe_name};
use crate::types::WallpaperState;

impl WallpaperService {
    pub(crate) fn toggle_rotation_item(
        &self,
        name: &str,
    ) -> Result<WallpaperState, WallpaperError> {
        if !is_safe_name(name) || is_desktop_wallpaper(name) {
            return Err(WallpaperError::InvalidName);
        }
        let removing = self
            .desktop
            .read(|s| s.wallpaper_rotation_names.iter().any(|n| n == name));
        if !removing && !self.storage.exists(name) {
            return Err(WallpaperError::NotFound);
        }
        self.desktop.update(|s| {
            if let Some(pos) = s.wallpaper_rotation_names.iter().position(|n| n == name) {
                s.wallpaper_rotation_names.remove(pos);
            } else {
                s.wallpaper_rotation_names.push(name.to_owned());
            }
        });
        self.reconcile_rotation();
        self.publish_state();
        Ok(self.state())
    }

    pub(crate) fn set_rotation(&self, enabled: bool) -> WallpaperState {
        if !enabled {
            self.desktop.update(|s| {
                s.wallpaper_rotation = false;
            });
            self.publish_state();
            return self.state();
        }
        let available = self.storage.list();
        self.list_slice.set_if_changed(available.clone());
        self.desktop.update(|s| {
            let names = rotation::initial_names(
                &s.wallpaper_rotation_names,
                &s.background_image,
                &available,
            );
            s.wallpaper_rotation_names = names;
            s.wallpaper_rotation = true;
            if let Some(first) = s.wallpaper_rotation_names.first()
                && !s.wallpaper_rotation_names.contains(&s.background_image)
            {
                s.background_image = first.clone();
            }
        });
        self.set_desktop_lost(false);
        self.publish_state();
        self.state()
    }

    pub(crate) fn advance_slideshow(&self) -> WallpaperState {
        let unit: f64 = rand::random();
        self.advance_slideshow_with(unit)
    }

    pub(crate) fn advance_slideshow_with(&self, unit: f64) -> WallpaperState {
        let s = self.desktop.get();
        let next = rotation::pick_next(
            &s.wallpaper_rotation_names,
            &s.background_image,
            s.wallpaper_rotation_order,
            unit,
        );
        if let Some(next) = next
            && next != s.background_image
        {
            self.desktop.update(|settings| {
                settings.background_image = next;
            });
            self.publish_state();
        }
        self.state()
    }

    pub(super) fn reconcile_rotation(&self) {
        let s = self.desktop.get();
        if !s.wallpaper_rotation {
            return;
        }
        let available = self.storage.list();
        let kept = rotation::clean_names(&s.wallpaper_rotation_names, &available);
        let needs_names = kept != s.wallpaper_rotation_names;
        let next_bg = if !kept.is_empty() && !kept.contains(&s.background_image) {
            Some(kept[0].clone())
        } else {
            None
        };
        if needs_names || next_bg.is_some() {
            self.desktop.update(|settings| {
                settings.wallpaper_rotation_names = kept;
                if let Some(bg) = next_bg {
                    settings.background_image = bg;
                }
            });
        }
    }

    pub(super) fn spawn_slideshow(self: &Arc<Self>) -> JoinHandle<()> {
        let weak = Arc::downgrade(self);
        let wake = Arc::clone(&self.wake_slideshow);
        let mut stop = self.stop.subscribe();
        self.runtime.spawn(async move {
            let mut tracked: Option<(u16, String)> = None;
            let mut remaining = Duration::ZERO;
            loop {
                if *stop.borrow() {
                    return;
                }
                let (active, minutes, current, visible) = {
                    let Some(service) = weak.upgrade() else {
                        return;
                    };
                    let (active, minutes, current) = service.desktop.read(|s| {
                        let active = s.wallpaper_rotation
                            && s.wallpaper_rotation_names.len() > 1
                            && !s.background_image.is_empty();
                        (
                            active,
                            s.wallpaper_rotation_minutes,
                            s.background_image.clone(),
                        )
                    });
                    (active, minutes, current, service.window.get().visible)
                };
                if !active {
                    tracked = None;
                    tokio::select! {
                        _ = stop.changed() => return,
                        () = wake.notified() => {}
                    }
                    continue;
                }
                let key = (minutes, current);
                if tracked.as_ref() != Some(&key) {
                    tracked = Some(key.clone());
                    remaining = rotation::interval_for(minutes);
                }
                if !visible {
                    tokio::select! {
                        _ = stop.changed() => return,
                        () = wake.notified() => {}
                    }
                    continue;
                }
                let started = Instant::now();
                let deadline = started + remaining;
                tokio::select! {
                    _ = stop.changed() => return,
                    () = tokio::time::sleep_until(deadline) => {
                        tracked = None;
                        let Some(service) = weak.upgrade() else {
                            return;
                        };
                        service.advance_slideshow();
                    }
                    () = wake.notified() => {
                        remaining = remaining.saturating_sub(started.elapsed());
                    }
                }
            }
        })
    }
}
