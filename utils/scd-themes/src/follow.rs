use std::sync::{Arc, Weak};
use std::time::Duration;

use rand::Rng;
use sc_app::{Builder, Change};
use scd_instance::InstanceHandle;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::watch;

use crate::manager::ThemesManager;
use crate::seams::Clock;

pub(crate) fn spawn_watcher(
    app: &Builder,
    weak: Weak<ThemesManager>,
    instance: InstanceHandle,
    mut stop: watch::Receiver<bool>,
) {
    let mut bus = app.store().bus().subscribe();
    let mut safe_mode_rx = instance.safe_mode_requests();
    app.runtime().spawn(async move {
        loop {
            tokio::select! {
                _ = stop.wait_for(|&stopped| stopped) => return,
                safe = safe_mode_rx.recv() => {
                    let Some(manager) = weak.upgrade() else {
                        return;
                    };
                    match safe {
                        Ok(()) => manager.safe_mode_off(true),
                        Err(RecvError::Lagged(_)) => manager.safe_mode_off(true),
                        Err(RecvError::Closed) => {}
                    }
                }
                change = bus.recv() => {
                    let Some(manager) = weak.upgrade() else {
                        return;
                    };
                    match change {
                        Ok(Change::Slice(slice)) if slice.key.as_ref() == scd_settings::SLICE_KEY => {
                            manager.on_desktop_settings_changed();
                        }
                        Ok(Change::Slice(slice)) if slice.key.as_ref() == scd_instance::SLICE_KEY => {
                            if instance.slice().get().safe_mode {
                                manager.safe_mode_off(true);
                            }
                        }
                        Ok(_) => {}
                        Err(RecvError::Lagged(_)) => {
                            manager.publish_custom_css();
                            manager.publish_active_and_look();
                        }
                        Err(RecvError::Closed) => return,
                    }
                }
            }
        }
    });
}

pub(crate) fn spawn_scheduler(
    app: &Builder,
    weak: Weak<ThemesManager>,
    clock: Arc<dyn Clock>,
    startup_idle: Duration,
    check_interval: Duration,
    check_jitter: Duration,
    mut stop: watch::Receiver<bool>,
) {
    app.runtime().spawn(async move {
        tokio::select! {
            _ = stop.wait_for(|&stopped| stopped) => return,
            _ = clock.sleep(startup_idle) => {}
        }
        if let Some(manager) = weak.upgrade() {
            if !manager.doc.read(|d| d.installed.is_empty()) {
                let _ = manager.refresh(false).await;
                manager.repair_missing().await;
            }
        } else {
            return;
        }
        loop {
            let jitter_ms = if check_jitter.is_zero() {
                0
            } else {
                rand::rng().random_range(0..=check_jitter.as_millis() as u64)
            };
            let wait = check_interval + Duration::from_millis(jitter_ms);
            tokio::select! {
                _ = stop.wait_for(|&stopped| stopped) => return,
                _ = clock.sleep(wait) => {}
            }
            let Some(manager) = weak.upgrade() else {
                return;
            };
            if !manager.doc.read(|d| d.installed.is_empty()) {
                let _ = manager.refresh(false).await;
            }
        }
    });
}
