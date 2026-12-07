use std::sync::PoisonError;
use std::time::Duration;

use sc_app::App;
use sc_chat::Millis;
use sc_chat_app::{BACKDROP_FAMILY, STATUS_KEY as CHAT_STATUS_KEY};
use sc_pay::SUBSCRIPTION_KEY;
use sc_rooms::{CHAT_KEY, RoomState, STATE_KEY};
use scd_themes::LOOK_KEY;
use tokio::sync::watch;

use crate::ui_chat::build::read_slice;
use crate::ui_chat::build_devices::now_ms;

use super::ChatRoomUiController;

fn next_wakeup_ms(ctrl: &ChatRoomUiController, app: &App, now: Millis) -> Option<u64> {
    let mut earliest: Option<Millis> = None;
    let mut second_tick = false;
    {
        let local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        for ts in [
            local.pending_title.as_ref().map(|p| p.until),
            local.pending_chat.as_ref().map(|p| p.until),
            local.pending_links.as_ref().map(|p| p.until),
            local.pending_slow.as_ref().map(|p| p.until),
            local.pending_images.as_ref().map(|p| p.until),
        ]
        .into_iter()
        .flatten()
        {
            if ts > now {
                earliest = Some(earliest.map_or(ts, |e| e.min(ts)));
            }
        }
        for ts in [local.cover_wait_until, local.suggest_wait_until]
            .into_iter()
            .flatten()
        {
            if ts > now {
                second_tick = true;
                earliest = Some(earliest.map_or(ts, |e| e.min(ts)));
            }
        }
    }
    if let Some(state) = read_slice::<RoomState>(app.store(), STATE_KEY) {
        let self_id = state.self_id.as_deref();
        if let Some(until) = self_id
            .and_then(|id| state.members.iter().find(|m| m.user_id == id))
            .and_then(|m| m.muted_until)
            && until > now
        {
            second_tick = true;
            earliest = Some(earliest.map_or(until, |e| e.min(until)));
        }
    }
    if second_tick {
        return Some(1000);
    }
    earliest.map(|ts| ts.saturating_sub(now).clamp(100, 15_000) as u64)
}

pub(crate) async fn run_clock(
    app: App,
    ctrl: ChatRoomUiController,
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
                    let flags = ctrl.expire_timers(now_ms());
                    if flags.shell {
                        ctrl.sync_shell(&app);
                    }
                    if flags.header {
                        ctrl.sync_header(&app);
                    }
                    if flags.rules {
                        ctrl.sync_rules(&app);
                    }
                    if flags.cover {
                        ctrl.sync_cover(&app);
                    }
                    if flags.suggest {
                        ctrl.sync_suggest(&app);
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

pub(crate) fn handle_keys(ctrl: &ChatRoomUiController, app: &App, keys: &[String]) {
    let has = |target: &str| keys.iter().any(|k| k == target);
    let has_state = has(STATE_KEY);
    let has_chat = has(CHAT_KEY) || has(CHAT_STATUS_KEY);
    let has_settings = has(sc_settings::SLICE_KEY);
    let has_look = has(LOOK_KEY);
    let has_pay = has(SUBSCRIPTION_KEY);
    let has_backdrop = keys.iter().any(|k| k.starts_with(BACKDROP_FAMILY));
    let has_list = keys
        .iter()
        .any(|k| k.starts_with("list:") || k.starts_with("track:") || k.starts_with("playlist:"));

    if has_state {
        ctrl.check_room_change(app);
        ctrl.clear_settled_pending(app);
    }
    if has_state || has_chat {
        ctrl.sync_shell(app);
    }
    if has_state || has_chat || has_settings {
        ctrl.sync_header(app);
    }
    if has_state || has_look {
        ctrl.sync_sleeve(app);
    }
    if has_state || has_chat || has_pay {
        ctrl.sync_members(app);
    }
    if has_state || has_chat || has_settings || has_pay || has_backdrop {
        ctrl.sync_rules(app);
    }
    if has_state || has_pay || has_list {
        ctrl.sync_cover(app);
    }
    if has_state || has_list {
        ctrl.sync_suggest(app);
    }
    if has_state || has_chat {
        ctrl.wake_clock();
    }
}
