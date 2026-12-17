use std::sync::PoisonError;
use std::time::Duration;

use sc_app::{App, Body, Request};
use sc_chat::{ConversationKind, MemberState, Millis};
use sc_chat_app::{
    BACKDROP_FAMILY, CONFIG_KEY, CONV_FAMILY, Chat, ChatBackdrop, ChatConv, ChatState, LIST_KEY,
    MEDIA_FAMILY, MEMBERS_FAMILY, STATUS_KEY, STORAGE_KEY, UPLOAD_FAMILY,
};
use sc_rooms::{CHAT_KEY as ROOM_CHAT_KEY, RoomState, STATE_KEY as ROOM_STATE_KEY};
use scd_themes::LOOK_KEY;
use tokio::sync::watch;
use uuid::Uuid;

use crate::ui_chat::build::read_slice;
use crate::ui_chat::build_devices::now_ms;

use super::ChatBackdropUiController;
use super::build::{backdrop_of, room_conv_id, self_user_id, sets_backdrop};
use super::luminance::measure_bytes;

const MAX_LUMINANCE_CACHE: usize = 128;

fn next_wakeup_ms(ctrl: &ChatBackdropUiController, app: &App, now: Millis) -> Option<u64> {
    let mut earliest: Option<Millis> = None;
    let mut second_tick = false;
    {
        let local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        for p in local.pending.values() {
            if p.until > now {
                earliest = Some(earliest.map_or(p.until, |e| e.min(p.until)));
            }
        }
        for until in local.limited.values() {
            if *until > now {
                second_tick = true;
                earliest = Some(earliest.map_or(*until, |e| e.min(*until)));
            }
        }
        for f in local.failed_imgs.values() {
            if f.retry_at > now {
                earliest = Some(earliest.map_or(f.retry_at, |e| e.min(f.retry_at)));
            }
        }
        if let Some(p) = &local.problem
            && let Some(until) = p.until
            && until > now
        {
            second_tick = true;
            earliest = Some(earliest.map_or(until, |e| e.min(until)));
        }
    }
    if let Some(conv) = ctrl.dialog_conv(app) {
        if let Some(bg) = backdrop_of(app.store(), &conv)
            && let Some(until) = bg.limited_until
            && until > now
        {
            second_tick = true;
            earliest = Some(earliest.map_or(until, |e| e.min(until)));
        }
        if let Some(room) = read_slice::<RoomState>(app.store(), ROOM_STATE_KEY)
            && let Some(until) = room.backdrop_cooldown_until
            && until > now
        {
            second_tick = true;
            earliest = Some(earliest.map_or(until, |e| e.min(until)));
        }
    }
    if second_tick {
        return Some(1000);
    }
    earliest.map(|ts| ts.saturating_sub(now).clamp(100, 30_000) as u64)
}

pub(crate) async fn run_clock(
    app: App,
    ctrl: ChatBackdropUiController,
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
                    let expired_convs = ctrl.expire_timers(now_ms());
                    for conv in expired_convs {
                        ctrl.sync_layer(&app, &conv);
                    }
                    ctrl.sync_dialog(&app);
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

pub(crate) fn maybe_measure_luminance(app: &App, ctrl: &ChatBackdropUiController, conv_id: &str) {
    if !app.drawing() {
        return;
    }
    let Some(bg) = backdrop_of(app.store(), conv_id) else {
        return;
    };
    let Some(media_id) = bg.media_id else {
        return;
    };
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.luminance.contains_key(&media_id) || !local.luminance_inflight.insert(media_id) {
            return;
        }
    }
    let app_run = app.clone();
    let ctrl = ctrl.clone();
    let conv = conv_id.to_owned();
    app.runtime().spawn(async move {
        let req = Request {
            path: format!("{media_id}/image"),
            query: String::new(),
            headers: Vec::new(),
        };
        let res = app_run.serve(sc_chat_app::MEDIA_ROUTE, req).await;
        let measured = if res.status == 200 {
            match res.body {
                Body::Bytes(bytes) => tokio::task::spawn_blocking(move || measure_bytes(&bytes))
                    .await
                    .ok()
                    .flatten(),
                Body::Stream(_) => None,
            }
        } else {
            None
        };
        {
            let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
            local.luminance_inflight.remove(&media_id);
            if let Some(light) = measured {
                if local.luminance.len() >= MAX_LUMINANCE_CACHE {
                    local.luminance.clear();
                }
                local.luminance.insert(media_id, light);
            }
        }
        if measured.is_some() && app_run.drawing() {
            ctrl.sync_layer(&app_run, &conv);
        }
    });
}

pub(crate) fn maybe_load_peer_ready(app: &App, ctrl: &ChatBackdropUiController, conv_id: &str) {
    if !app.drawing() {
        return;
    }
    let Some(conv) = read_slice::<ChatConv>(app.store(), &format!("{CONV_FAMILY}{conv_id}")) else {
        return;
    };
    if conv.kind != ConversationKind::Direct || !sets_backdrop(&conv) {
        return;
    }
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.peer_ready.contains_key(conv_id) || !local.peer_inflight.insert(conv_id.to_owned())
        {
            return;
        }
    }
    let app_run = app.clone();
    let ctrl = ctrl.clone();
    let cid = conv_id.to_owned();
    let conv_uuid = conv.id;
    app.runtime().spawn(async move {
        let chat = app_run.state::<Chat>().clone();
        let ready = chat
            .runtime()
            .members(conv_uuid)
            .await
            .ok()
            .filter(|list| !list.is_empty())
            .map(|list| {
                let me = self_user_id(app_run.store());
                list.iter().any(|m| {
                    me.as_deref().is_none_or(|id| m.user.id != id)
                        && m.state == MemberState::Active
                        && m.accepted
                })
            });
        {
            let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
            local.peer_inflight.remove(&cid);
            if let Some(val) = ready {
                local.peer_ready.insert(cid.clone(), val);
            }
        }
        if ready.is_some() && app_run.drawing() {
            ctrl.sync_layer(&app_run, &cid);
            ctrl.sync_dialog(&app_run);
        }
    });
}

pub(crate) fn handle_keys(ctrl: &ChatBackdropUiController, app: &App, keys: &[String]) {
    if keys.iter().any(|k| k == STATUS_KEY) {
        let user = read_slice::<ChatState>(app.store(), STATUS_KEY).and_then(|s| s.user);
        let switched = {
            let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
            if local.last_account != user {
                let had_prev = local.last_account.is_some();
                local.last_account = user;
                had_prev
            } else {
                false
            }
        };
        if switched {
            ctrl.reset_on_account_switch(app);
            return;
        }
    }

    let mut dirty_convs = Vec::new();
    let mut sync_all_layers = false;
    let mut need_dialog = false;
    let mut need_stored = false;

    for key in keys {
        if let Some(cid) = key.strip_prefix(BACKDROP_FAMILY) {
            dirty_convs.push(cid.to_owned());
            need_dialog = true;
        } else if let Some(cid) = key.strip_prefix(CONV_FAMILY) {
            dirty_convs.push(cid.to_owned());
            need_dialog = true;
        } else if let Some(cid) = key.strip_prefix(MEMBERS_FAMILY) {
            dirty_convs.push(cid.to_owned());
            need_dialog = true;
        } else if key == LOOK_KEY || key == CONFIG_KEY || key == STATUS_KEY || key == LIST_KEY {
            sync_all_layers = true;
            need_dialog = true;
        } else if key == ROOM_STATE_KEY || key == ROOM_CHAT_KEY {
            if let Some(rc) = room_conv_id(app.store()) {
                dirty_convs.push(rc);
            }
            need_dialog = true;
        } else if key.starts_with(UPLOAD_FAMILY) {
            sync_all_layers = true;
            need_dialog = true;
        } else if key == STORAGE_KEY || key.starts_with(MEDIA_FAMILY) {
            need_stored = true;
            if key.starts_with(MEDIA_FAMILY) {
                sync_all_layers = true;
            }
        }
    }

    if sync_all_layers {
        ctrl.sync_all_layers(app);
    } else {
        dirty_convs.sort();
        dirty_convs.dedup();
        for cid in dirty_convs {
            ctrl.ensure_tracked(app, &cid);
            ctrl.sync_layer(app, &cid);
        }
    }
    if need_dialog {
        ctrl.sync_dialog(app);
        ctrl.wake_clock();
    }
    if need_stored {
        ctrl.sync_stored(app);
    }
}

pub(crate) fn current_dialog_media_id(app: &App, ctrl: &ChatBackdropUiController) -> Option<Uuid> {
    let conv = ctrl.dialog_conv(app)?;
    read_slice::<ChatBackdrop>(app.store(), &format!("{BACKDROP_FAMILY}{conv}"))
        .and_then(|b| b.media_id)
}
