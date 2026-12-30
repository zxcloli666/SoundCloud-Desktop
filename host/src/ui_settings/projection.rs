use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use sc_app::App;
use scd_storage::StorageRelocateProgress;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

use super::{RelocateController, SettingsController, SettingsSlices};
use crate::ui_gate::{Batch, main_visible, run_projection_with_pause};

const STORAGE_POLL: Duration = Duration::from_secs(3);

pub fn bind(app: &App, slices: SettingsSlices) -> AbortHandle {
    let rt = app.runtime().clone();
    let app = app.clone();
    let controller = app.state::<SettingsController>().clone();
    let relocate = app.state::<RelocateController>().clone();
    controller.attach(slices);
    let mut events = app.store().bus().subscribe_events();

    rt.spawn(async move {
        let visible = AtomicBool::new(main_visible(&app));
        let project = run_projection_with_pause(
            app.store().clone(),
            app.watch_drawing(),
            |batch| {
                let mut current_visible = visible.load(Ordering::Relaxed);
                let reopened = batch.main_reopened(&app, &mut current_visible);
                visible.store(current_visible, Ordering::Relaxed);
                let (search, storage) = match batch {
                    Batch::All => {
                        relocate.on_show(&app);
                        (true, true)
                    }
                    Batch::Keys(keys) => {
                        let mut search = false;
                        let mut storage = false;
                        for key in keys {
                            match key.as_str() {
                                sc_settings::SLICE_KEY
                                | sc_chat_app::CONFIG_KEY
                                | sc_chat_app::STATUS_KEY => search = true,
                                sc_cache::SAVED_KEY | sc_cache::BULK_KEY => storage = true,
                                scd_storage::SLICE_KEY => relocate.on_location_change(&app),
                                _ => {}
                            }
                        }
                        (search, storage)
                    }
                };
                if search && controller.has_query() {
                    controller.run_search(&app);
                }
                if reopened && controller.is_appearance_mounted() {
                    crate::ui_appearance::on_appearance_open(&app);
                }
                if (storage || reopened) && current_visible && controller.is_storage_mounted() {
                    controller.refresh.notify_one();
                }
            },
            || {
                visible.store(false, Ordering::Relaxed);
            },
        );
        let poll = async {
            loop {
                tokio::select! {
                    _ = controller.refresh.notified() => {}
                    _ = tokio::time::sleep(STORAGE_POLL), if main_visible(&app) && controller.is_storage_mounted() => {}
                }
                if main_visible(&app) && controller.is_storage_mounted() {
                    controller.refresh_storage(&app).await;
                }
            }
        };
        tokio::pin!(project, poll);
        loop {
            tokio::select! {
                _ = &mut project => return,
                _ = &mut poll => return,
                event = events.recv() => match event {
                    Ok(ev) if app.drawing() && ev.name.as_ref() == scd_storage::PROGRESS_EVENT => {
                        if let Ok(progress) = serde_json::from_value::<StorageRelocateProgress>((*ev.payload).clone()) {
                            relocate.on_progress(progress);
                        }
                    }
                    Err(RecvError::Lagged(_)) if app.drawing() => relocate.on_show(&app),
                    Err(RecvError::Closed) => return,
                    _ => {}
                }
            }
        }
    })
    .abort_handle()
}

#[cfg(test)]
mod tests {
    use super::super::MountState;

    #[test]
    fn only_latest_storage_result_belongs_to_the_active_page() {
        let mut state = MountState {
            active: true,
            page: Some("storage".into()),
            storage_request: 3,
            ..Default::default()
        };
        assert!(!state.accepts_storage(2));
        assert!(state.accepts_storage(3));
        state.active = false;
        assert!(!state.accepts_storage(3));
        state.active = true;
        state.page = Some("appearance".into());
        assert!(!state.accepts_storage(3));
    }
}
