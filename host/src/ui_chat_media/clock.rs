use std::sync::PoisonError;
use std::time::Duration;

use sc_app::App;
use sc_chat::{ChatError, Millis};
use sc_chat_app::{
    COMPOSE_FAMILY, CONFIG_KEY, CONV_FAMILY, ChatAttachGate, ChatCompose, ChatDropNotice,
    ChatDropNoticeKind, ChatState, ChatStorage, DROP_EVENT, GALLERY_FAMILY, MEDIA_FAMILY,
    MSG_FAMILY, STATUS_KEY, STORAGE_KEY, THREAD_FAMILY, UPLOAD_FAMILY,
};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::watch;

use crate::ui_chat::build::read_slice;
use crate::ui_chat::build_devices::now_ms;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatMediaUiController;
use super::types::ChatGateNoteView;

fn next_wakeup_ms(ctrl: &ChatMediaUiController, app: &App, now: Millis) -> Option<u64> {
    let mut earliest: Option<Millis> = None;
    let mut active_second = false;
    {
        let local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        for ts in [
            local.usage_cooldown_until,
            local.items_cooldown_until,
            local.delete_confirm.as_ref().and_then(|d| d.cooldown_until),
            local.delete_all.as_ref().and_then(|d| d.cooldown_until),
        ]
        .into_iter()
        .flatten()
        {
            if ts > now {
                active_second = true;
                earliest = Some(earliest.map_or(ts, |e| e.min(ts)));
            }
        }
        for applying in local.avatar_applying.values() {
            if applying.until_ms > now {
                earliest = Some(earliest.map_or(applying.until_ms, |e| e.min(applying.until_ms)));
            }
        }
        if let Some(undo) = &local.album_undo
            && undo.until_ms > now
        {
            earliest = Some(earliest.map_or(undo.until_ms, |e| e.min(undo.until_ms)));
        }
    }
    if let Some(storage) = read_slice::<ChatStorage>(app.store(), STORAGE_KEY)
        && let Some(until) = storage.undo_until
        && until > now
    {
        active_second = true;
        earliest = Some(earliest.map_or(until, |e| e.min(until)));
    }
    if active_second {
        return Some(1000);
    }
    earliest.map(|ts| ts.saturating_sub(now).clamp(100, 15_000) as u64)
}

pub(crate) async fn run_clock(
    app: App,
    ctrl: ChatMediaUiController,
    mut drawing: watch::Receiver<bool>,
) {
    loop {
        if !*drawing.borrow() {
            if drawing.changed().await.is_err() {
                return;
            }
            continue;
        }
        let Some(wait_ms) = next_wakeup_ms(&ctrl, &app, now_ms()) else {
            tokio::select! {
                _ = ctrl.clock_wake.notified() => {}
                res = drawing.changed() => {
                    if res.is_err() {
                        return;
                    }
                }
            }
            continue;
        };
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_millis(wait_ms)) => {
                if *drawing.borrow() {
                    let now = now_ms();
                    let (need_uploads, need_overlays, need_summary) =
                        ctrl.expire_timers(&app, now);
                    if need_uploads {
                        ctrl.sync_uploads(&app);
                    }
                    if need_overlays {
                        ctrl.sync_overlays(&app);
                    }
                    if need_summary {
                        ctrl.sync_storage_summary(&app);
                    }
                }
            }
            _ = ctrl.clock_wake.notified() => {}
            res = drawing.changed() => {
                if res.is_err() {
                    return;
                }
            }
        }
    }
}

pub(crate) async fn run_drop_events(app: App, ctrl: ChatMediaUiController) {
    let mut events = app.store().bus().subscribe_events();
    loop {
        match events.recv().await {
            Ok(event) => {
                if event.name.as_ref() != DROP_EVENT {
                    continue;
                }
                if let Ok(notice) =
                    serde_json::from_value::<ChatDropNotice>((*event.payload).clone())
                {
                    handle_drop_notice(&app, &ctrl, notice);
                }
            }
            Err(RecvError::Closed) => return,
            Err(RecvError::Lagged(_)) => {}
        }
    }
}

fn handle_drop_notice(app: &App, ctrl: &ChatMediaUiController, notice: ChatDropNotice) {
    match notice.kind {
        ChatDropNoticeKind::OutsideThread => {
            push_toast(app, ToastTone::Info, "chat.drop.outside_thread", None);
        }
        ChatDropNoticeKind::NotAudio => {
            push_toast(app, ToastTone::Info, "chat.drop.not_audio", None);
        }
        ChatDropNoticeKind::GateBlocked => {
            let conv = notice.conv;
            let room_host = conv
                .and_then(|c| {
                    read_slice::<ChatCompose>(app.store(), &format!("{COMPOSE_FAMILY}{c}"))
                })
                .is_some_and(|c| c.room_host);
            let gate = match notice.error {
                Some(ChatError::MediaStarRequired) => Some(ChatAttachGate::Locked),
                Some(ChatError::MediaUploadsPaused) => Some(ChatAttachGate::Paused),
                Some(ChatError::RoomStarRequired) => Some(ChatAttachGate::RoomHost),
                _ => None,
            };
            if let (Some(conv), Some(gate)) = (conv, gate) {
                {
                    let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                    local.gate_note = Some(ChatGateNoteView {
                        conv_id: conv.to_string(),
                        gate,
                        room_host,
                    });
                }
                if app.drawing() {
                    ctrl.sync_overlays(app);
                }
            } else {
                let key = match notice.error {
                    Some(ChatError::NotMember) => "chat.error.not_member",
                    Some(ChatError::Unavailable) => "chat.error.unavailable",
                    _ => "chat.error.generic",
                };
                push_toast(app, ToastTone::Bad, key, None);
            }
        }
        ChatDropNoticeKind::Attached => {}
    }
}

pub(crate) fn handle_keys(ctrl: &ChatMediaUiController, app: &App, keys: &[String]) {
    if keys.iter().any(|k| k == STATUS_KEY) {
        let user = read_slice::<ChatState>(app.store(), STATUS_KEY).and_then(|s| s.user);
        let switched = {
            let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
            if local.last_account != user {
                local.last_account = user;
                true
            } else {
                false
            }
        };
        if switched {
            ctrl.reset_on_account_switch(app);
            return;
        }
    }

    let has_upload = keys
        .iter()
        .any(|k| k.starts_with(UPLOAD_FAMILY) || k.starts_with(CONV_FAMILY) || k == STATUS_KEY);
    let has_storage = keys.iter().any(|k| k == STORAGE_KEY);
    let has_config = keys.iter().any(|k| k == CONFIG_KEY);
    let has_conv = keys.iter().any(|k| k.starts_with(CONV_FAMILY));
    let has_viewer_source = keys.iter().any(|k| {
        k.starts_with(THREAD_FAMILY)
            || k.starts_with(GALLERY_FAMILY)
            || k.starts_with(MSG_FAMILY)
            || k.starts_with(MEDIA_FAMILY)
    });

    if has_upload {
        ctrl.sync_uploads(app);
    }
    if has_storage || has_config {
        ctrl.sync_storage_meter(app);
    }
    if has_storage {
        ctrl.prune_picks(app);
        ctrl.sync_storage_items(app);
        ctrl.sync_storage_summary(app);
        ctrl.wake_clock();
    } else if has_config || (has_conv && ctrl.storage_mounted()) {
        ctrl.sync_storage_summary(app);
    }
    if has_viewer_source {
        ctrl.refresh_viewer_if_open(app);
    }
}
