use std::sync::Arc;

use sc_app::{Builder, Change};
use sc_chat_app::{BADGE_KEY, Chat, ChatBadge, ChatState, STATUS_KEY};
use sc_notify::BadgeState;
use scd_chat::DockHandle;
use scd_settings::DesktopSettingsHandle;
use scd_tray::TrayHandle;
use serde::de::DeserializeOwned;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::watch;
use tokio::task::AbortHandle;

const BASE_TITLE: &str = "SoundCloud Desktop";

pub struct Follow {
    pub chat: Chat,
    pub dock: DockHandle,
    pub desktop: DesktopSettingsHandle,
    pub tray: TrayHandle,
    pub title: Arc<watch::Sender<String>>,
}

pub fn title_channel() -> Arc<watch::Sender<String>> {
    Arc::new(watch::Sender::new(BASE_TITLE.to_owned()))
}

pub fn follow(app: &Builder, follow: Follow) -> AbortHandle {
    let store = app.store().clone();
    let mut bus = store.bus().subscribe();
    app.runtime()
        .spawn(async move {
            let mut streaming = false;
            loop {
                let badge: ChatBadge = read(&store, BADGE_KEY).unwrap_or_default();
                let state = BadgeState {
                    count: badge.count,
                    mention: badge.mention,
                };
                follow.tray.set_unread(state.has_unread());
                follow.title.send_if_modified(|title| {
                    let next = state.title(BASE_TITLE);
                    let changed = *title != next;
                    *title = next;
                    changed
                });
                if let Some(user) =
                    read::<ChatState>(&store, STATUS_KEY).and_then(|status| status.user)
                {
                    follow.dock.update(|dock| dock.claim(&user));
                }
                let obs = follow.desktop.get().obs_enabled;
                if obs != streaming {
                    streaming = obs;
                    follow.chat.set_streaming(obs);
                }
                loop {
                    match bus.recv().await {
                        Ok(Change::Slice(slice)) if watched(&slice.key) => break,
                        Ok(_) => {}
                        Err(RecvError::Lagged(_)) => break,
                        Err(RecvError::Closed) => return,
                    }
                }
            }
        })
        .abort_handle()
}

fn watched(key: &str) -> bool {
    key == BADGE_KEY || key == STATUS_KEY || key == scd_settings::SLICE_KEY
}

fn read<T: DeserializeOwned>(store: &sc_app::Store, key: &str) -> Option<T> {
    let found = store.get(key)?;
    serde_json::from_value((*found.value).clone()).ok()
}
