use std::sync::PoisonError;
use std::time::Duration;

use sc_app::App;
use sc_chat_app::{CONV_FAMILY, LIST_KEY, MEMBERS_FAMILY, MSG_FAMILY, PUBLIC_KEY};
use sc_rooms::{CHAT_KEY as ROOM_CHAT_KEY, Rooms, STATE_KEY as ROOM_STATE_KEY};
use tokio::sync::watch;

use crate::ui_chat::build_devices::now_ms;
use crate::ui_chat::time::next_local_midnight;

use super::ChatThreadUiController;
use super::build_live::{has_open_thread_key, keys_have_expiring, scan_expiring_msgs};

const ROOM_POLL_MS: u64 = 30_000;
const EXPIRY_TICK_MS: i64 = 30_000;

fn next_wakeup_ms(ctrl: &ChatThreadUiController, now: i64) -> u64 {
    let mut earliest = next_local_midnight(now);
    let active_second = ctrl.clock_slice.read(|c| {
        c.public_slow_left_s > 0
            || c.public_mute_left_s > 0
            || c.public_gate_left_s > 0
            || c.public_newcomer_left_s > 0
    });
    let has_expiring = ctrl
        .local
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .has_expiring;
    if active_second {
        earliest = earliest.min(now.saturating_add(1000));
    } else if has_expiring {
        let next_bucket = ((now / EXPIRY_TICK_MS) + 1) * EXPIRY_TICK_MS;
        earliest = earliest.min(next_bucket);
    }
    earliest.saturating_sub(now).clamp(250, 3_600_000) as u64
}

pub(crate) async fn run_clock(
    app: App,
    ctrl: ChatThreadUiController,
    mut drawing: watch::Receiver<bool>,
) {
    loop {
        if !*drawing.borrow() {
            if drawing.changed().await.is_err() {
                return;
            }
            continue;
        }
        let wait_ms = next_wakeup_ms(&ctrl, now_ms());
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_millis(wait_ms)) => {
                if *drawing.borrow() {
                    let has_exp = {
                        let local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                        local.has_expiring
                    };
                    if has_exp && !scan_expiring_msgs(app.store()) {
                        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                        local.has_expiring = false;
                    }
                    ctrl.sync_clock(&app);
                    if ctrl.public_log_open() {
                        ctrl.sync_public_log(&app);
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

pub(crate) async fn run_room_poll(
    app: App,
    ctrl: ChatThreadUiController,
    mut drawing: watch::Receiver<bool>,
) {
    loop {
        if !*drawing.borrow() {
            if drawing.changed().await.is_err() {
                return;
            }
            continue;
        }
        let codes: Vec<String> = {
            let local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
            local
                .rooms
                .iter()
                .filter(|(_, w)| w.refs > 0 && !w.closed)
                .map(|(code, _)| code.clone())
                .collect()
        };
        if codes.is_empty() {
            tokio::select! {
                _ = ctrl.rooms_wake.notified() => {}
                res = drawing.changed() => {
                    if res.is_err() {
                        return;
                    }
                }
            }
            continue;
        }
        for code in codes {
            if !*drawing.borrow() {
                break;
            }
            ctrl.refresh_room_preview(&app, &code).await;
        }
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_millis(ROOM_POLL_MS)) => {}
            _ = ctrl.rooms_wake.notified() => {}
            res = drawing.changed() => {
                if res.is_err() {
                    return;
                }
            }
        }
    }
}

impl ChatThreadUiController {
    pub(crate) async fn refresh_room_preview(&self, app: &App, code: &str) {
        let should = {
            let local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            local
                .rooms
                .get(code)
                .is_some_and(|w| w.refs > 0 && !w.closed)
        };
        if !should {
            return;
        }
        let res = app.state::<Rooms>().preview(code).await;
        {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            let mut closed = false;
            if let Some(watch) = local.rooms.get_mut(code) {
                watch.loading = false;
                match res {
                    Ok(preview) => {
                        if !preview.alive {
                            watch.closed = true;
                            closed = true;
                        }
                        watch.preview = Some(preview);
                    }
                    Err(_) => {
                        if watch.preview.is_none() {
                            watch.closed = true;
                            closed = true;
                        }
                    }
                }
            }
            if closed {
                local.closed_rooms.insert(code.to_owned());
            }
        }
        if app.drawing() {
            self.sync_room_preview(app, code);
        }
    }

    pub(crate) fn public_log_open(&self) -> bool {
        self.local
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .public_log
            .open
    }
}

pub(crate) fn handle_keys(ctrl: &ChatThreadUiController, app: &App, keys: &[String]) {
    if !has_open_thread_key(keys) {
        return;
    }
    let has_list_or_conv = keys.iter().any(|k| {
        k == LIST_KEY || k.starts_with(CONV_FAMILY) || k == ROOM_STATE_KEY || k == ROOM_CHAT_KEY
    });
    let has_people_or_members = keys.iter().any(|k| {
        k.starts_with(MEMBERS_FAMILY)
            || k.starts_with("list:followings")
            || k.starts_with("list:searchStrip")
            || k.starts_with("user:")
    });
    let has_public = keys.iter().any(|k| k == PUBLIC_KEY);
    let new_expiring =
        keys.iter().any(|k| k.starts_with(MSG_FAMILY)) && keys_have_expiring(app.store(), keys);

    if has_list_or_conv || has_people_or_members {
        ctrl.sync_modals(app);
    }
    if has_list_or_conv {
        ctrl.sync_share(app);
    }
    if new_expiring {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.has_expiring = true;
    }
    if has_public || new_expiring {
        ctrl.sync_clock(app);
        ctrl.wake_clock();
    }
    if has_public && ctrl.public_log_open() {
        ctrl.sync_public_log(app);
    }
    if keys.iter().any(|k| k == ROOM_STATE_KEY) {
        ctrl.sync_all_room_previews(app);
    }
}
