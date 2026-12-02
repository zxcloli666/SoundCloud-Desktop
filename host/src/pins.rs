use sc_app::{Builder, Change};
use sc_library::{LibraryNotice, NOTICE_EVENT};
use scd_settings::DesktopSettingsHandle;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

pub fn follow(app: &Builder, settings: DesktopSettingsHandle) -> AbortHandle {
    let mut bus = app.store().bus().subscribe();
    app.runtime()
        .spawn(async move {
            loop {
                let payload = match bus.recv().await {
                    Ok(Change::Event(event)) if &*event.name == NOTICE_EVENT => event.payload,
                    Ok(_) | Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => return,
                };
                match serde_json::from_value((*payload).clone()) {
                    Ok(LibraryNotice::PlaylistRenamed { urn, title }) => {
                        settings.rename_pinned_playlist(&urn, &title);
                    }
                    Ok(LibraryNotice::PlaylistDeleted { urn }) => {
                        settings.unpin_playlist(&urn);
                    }
                    _ => {}
                }
            }
        })
        .abort_handle()
}
