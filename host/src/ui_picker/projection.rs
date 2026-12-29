use std::sync::PoisonError;

use sc_app::App;
use serde_json::Value;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

use super::PickerController;
use crate::tray::OPEN_PLAYLIST_PICKER_EVENT;
use crate::ui_gate::{Batch, run_projection};

fn relevant(key: &str, urn: &str) -> bool {
    key == "list:my_playlists"
        || key.starts_with("list:playlists_with:")
        || key.starts_with("playlist:")
        || key == sc_settings::SLICE_KEY
        || key.strip_prefix("track:") == Some(urn)
}

pub fn bind(app: &App) -> AbortHandle {
    let rt = app.runtime().clone();
    let app = app.clone();
    let controller = app.state::<PickerController>().clone();
    let mut events = app.store().bus().subscribe_events();
    rt.spawn(async move {
        let project = run_projection(app.store().clone(), app.watch_drawing(), |batch| {
            let refresh = match batch {
                Batch::All => true,
                Batch::Keys(keys) => controller
                    .state
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .track_urn
                    .as_deref()
                    .is_some_and(|urn| keys.iter().any(|key| relevant(key, urn))),
            };
            if refresh {
                controller.sync(&app);
            }
        });
        tokio::pin!(project);
        loop {
            tokio::select! {
                _ = &mut project => return,
                ev = events.recv() => match ev {
                    Ok(ev) if ev.name.as_ref() == OPEN_PLAYLIST_PICKER_EVENT => {
                        if let Some(urn) = ev.payload.get("urn").and_then(Value::as_str) {
                            controller.open(&app, urn.to_owned());
                        }
                    }
                    Ok(_) | Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => return,
                }
            }
        }
    })
    .abort_handle()
}

#[cfg(test)]
mod tests {
    use super::relevant;

    #[test]
    fn track_details_refresh_only_the_selected_track() {
        assert!(relevant("track:sc:1", "sc:1"));
        assert!(!relevant("track:sc:12", "sc:1"));
        assert!(relevant("list:my_playlists", "sc:1"));
    }
}
