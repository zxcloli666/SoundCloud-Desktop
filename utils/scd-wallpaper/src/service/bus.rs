use std::sync::Arc;

use sc_app::{Builder, Change, WINDOW_KEY};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;

use crate::service::WallpaperService;
use crate::storage::is_desktop_wallpaper;

impl WallpaperService {
    pub(super) fn spawn_bus(self: &Arc<Self>, app: &Builder) -> JoinHandle<()> {
        let weak = Arc::downgrade(self);
        let mut bus = app.store().bus().subscribe();
        let mut stop = self.stop.subscribe();
        self.runtime.spawn(async move {
            loop {
                tokio::select! {
                    _ = stop.changed() => return,
                    change = bus.recv() => {
                        let Some(service) = weak.upgrade() else {
                            return;
                        };
                        match change {
                            Ok(Change::Slice(changed)) if &*changed.key == scd_settings::SLICE_KEY => {
                                service.reconcile_rotation();
                                let following = service
                                    .desktop
                                    .read(|s| is_desktop_wallpaper(&s.background_image));
                                if !following {
                                    service.set_desktop_lost(false);
                                }
                                service.publish_state();
                                service.wake_desktop.notify_one();
                                service.wake_slideshow.notify_one();
                            }
                            Ok(Change::Slice(changed)) if &*changed.key == WINDOW_KEY => {
                                service.wake_desktop.notify_one();
                                service.wake_slideshow.notify_one();
                            }
                            Ok(_) => {}
                            Err(RecvError::Lagged(_)) => {
                                service.reconcile_rotation();
                                service.publish_state();
                                service.wake_desktop.notify_one();
                                service.wake_slideshow.notify_one();
                            }
                            Err(RecvError::Closed) => return,
                        }
                    }
                }
            }
        })
    }
}
