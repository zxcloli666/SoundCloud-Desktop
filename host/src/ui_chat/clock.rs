use std::collections::HashSet;
use std::sync::PoisonError;
use std::time::Duration;

use sc_app::{App, Family};
use sc_chat::Millis;
use sc_chat_app::{
    BADGE_KEY, CONFIG_KEY, CONV_FAMILY, ChatConv, ChatGate, ChatList, ChatSearch, ChatState,
    DEVICES_KEY, LIST_KEY, SEARCH_KEY, STATUS_KEY, STORAGE_KEY, TOASTS_KEY,
};
use sc_link::{LOGIN_KEY, PROVIDER_KEY};
use sc_news::{
    CHANNEL_KEY as NEWS_CHANNEL_KEY, FEED_KEY as NEWS_FEED_KEY, NewsChannelSlice, NewsFeedSlice,
};
use sc_rooms::{CHAT_KEY as ROOM_CHAT_KEY, STATE_KEY as ROOM_STATE_KEY};
use scd_chat::DOCK_KEY;
use tokio::sync::watch;

use super::ChatUiController;
use super::build::read_slice;
use super::build_devices::now_ms;
use super::time::{MINUTE_MS, next_local_midnight, next_row_time_change, row_time_kind};
use super::types::ChatRowTimeView;

fn set_time_if_changed(family: &Family<ChatRowTimeView>, id: &str, at: Millis, now: Millis) {
    if at <= 0 {
        family.remove(id);
        return;
    }
    let next = ChatRowTimeView {
        at,
        kind: row_time_kind(at, now),
    };
    if family.read(id, |cur| *cur != next).unwrap_or(true) {
        family.set(id, next);
    }
}

pub(crate) fn sync_conv_time(app: &App, family: &Family<ChatRowTimeView>, id: &str, now: Millis) {
    let at = read_slice::<ChatConv>(app.store(), &format!("{CONV_FAMILY}{id}"))
        .and_then(|c| c.last)
        .map_or(0, |l| l.at);
    set_time_if_changed(family, id, at, now);
}

pub(crate) fn sync_news_times(app: &App, family: &Family<ChatRowTimeView>, now: Millis) {
    let channel_at = read_slice::<NewsChannelSlice>(app.store(), NEWS_CHANNEL_KEY)
        .and_then(|c| c.last)
        .and_then(|l| i64::try_from(l.published_at.saturating_mul(1000)).ok())
        .unwrap_or(0);
    set_time_if_changed(family, "news", channel_at, now);

    let feed = read_slice::<NewsFeedSlice>(app.store(), NEWS_FEED_KEY);
    let mut kept = HashSet::new();
    if let Some(feed) = feed {
        for item in feed.items {
            let key = format!("news:{}", item.id);
            let at = i64::try_from(item.published_at.saturating_mul(1000)).unwrap_or(0);
            set_time_if_changed(family, &key, at, now);
            kept.insert(key);
        }
    }
    for existing in family.ids() {
        if existing.starts_with("news:") && !kept.contains(&existing) {
            family.remove(&existing);
        }
    }
}

pub(crate) fn sync_search_times(app: &App, family: &Family<ChatRowTimeView>, now: Millis) {
    let search = read_slice::<ChatSearch>(app.store(), SEARCH_KEY);
    let mut kept = HashSet::new();
    if let Some(search) = search {
        for hit in search.hits {
            let key = format!("hit:{}:{}", hit.conv, hit.seq);
            set_time_if_changed(family, &key, hit.at, now);
            kept.insert(key);
        }
    }
    for existing in family.ids() {
        if existing.starts_with("hit:") && !kept.contains(&existing) {
            family.remove(&existing);
        }
    }
}

pub(crate) fn sync_all_times(app: &App, family: &Family<ChatRowTimeView>, now: Millis) {
    let list = read_slice::<ChatList>(app.store(), LIST_KEY).unwrap_or_default();
    let mut kept = HashSet::new();
    for id in list
        .ids
        .into_iter()
        .chain(list.requests)
        .chain(list.public_id)
    {
        let key = id.to_string();
        sync_conv_time(app, family, &key, now);
        kept.insert(key);
    }
    sync_news_times(app, family, now);
    sync_search_times(app, family, now);
    for existing in family.ids() {
        if existing != "news"
            && !existing.starts_with("news:")
            && !existing.starts_with("hit:")
            && !kept.contains(&existing)
        {
            family.remove(&existing);
        }
    }
}

pub(crate) fn refresh_changed_times(family: &Family<ChatRowTimeView>, now: Millis) {
    for id in family.ids() {
        let Some(cur) = family.read(&id, |v| *v) else {
            continue;
        };
        let next_kind = row_time_kind(cur.at, now);
        if next_kind != cur.kind {
            family.set(
                &id,
                ChatRowTimeView {
                    at: cur.at,
                    kind: next_kind,
                },
            );
        }
    }
}

fn devices_tick_needed(ctrl: &ChatUiController) -> bool {
    let mounted = ctrl
        .local
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .devices_mounted;
    ctrl.devices_slice.read(|d| {
        d.alert.is_some()
            || d.history_locked.is_some()
            || (mounted && (d.young.is_some() || !d.devices.is_empty()))
    })
}

fn next_wakeup_ms(ctrl: &ChatUiController, now: Millis) -> Millis {
    let mut earliest = next_local_midnight(now);
    for id in ctrl.time_family.ids() {
        if let Some(cur) = ctrl.time_family.read(&id, |v| *v)
            && let Some(at) = next_row_time_change(cur.at, cur.kind, now)
        {
            earliest = earliest.min(at);
        }
    }
    let has_daily_limit = ctrl.shell_slice.read(|s| s.device_limit_soon.is_some());
    if devices_tick_needed(ctrl) || has_daily_limit {
        let next_min = ((now / MINUTE_MS) + 1) * MINUTE_MS;
        earliest = earliest.min(next_min);
    }
    earliest.saturating_sub(now).max(1000)
}

pub(crate) async fn run_clock(
    app: App,
    ctrl: ChatUiController,
    mut drawing: watch::Receiver<bool>,
) {
    loop {
        if !*drawing.borrow() {
            if drawing.changed().await.is_err() {
                return;
            }
            continue;
        }
        let wait_ms = next_wakeup_ms(&ctrl, now_ms()).min(3_600_000) as u64;
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_millis(wait_ms)) => {
                if *drawing.borrow() {
                    let now = now_ms();
                    refresh_changed_times(&ctrl.time_family, now);
                    if devices_tick_needed(&ctrl) {
                        ctrl.sync_devices(&app);
                    }
                    if ctrl.shell_slice.read(|s| s.device_limit_soon.is_some()) {
                        ctrl.sync_shell(&app);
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

pub(crate) fn handle_keys(ctrl: &ChatUiController, app: &App, keys: &[String]) {
    let has = |target: &str| keys.iter().any(|k| k == target);
    let now = now_ms();
    let room_conv_changed = ctrl.shell_slice.read(|shell| {
        shell
            .room_conv_id
            .as_deref()
            .is_some_and(|id| keys.iter().any(|k| k == &format!("{CONV_FAMILY}{id}")))
    });
    let delete_conv_changed = {
        let local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local
            .delete_conv
            .as_deref()
            .is_some_and(|id| keys.iter().any(|k| k == &format!("{CONV_FAMILY}{id}")))
    };
    let has_people = keys.iter().any(|k| {
        k.starts_with("list:followings")
            || k.starts_with("list:searchStrip")
            || k.starts_with("user:")
    });

    if has(STATUS_KEY)
        && read_slice::<ChatState>(app.store(), STATUS_KEY)
            .is_some_and(|s| s.gate == ChatGate::Open)
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.keychain.retries > 0 || local.keychain.failed {
            local.keychain.retries = 0;
            local.keychain.failed = false;
            drop(local);
            ctrl.sync_relogin(app);
        }
    }

    if has(STATUS_KEY)
        || has(CONFIG_KEY)
        || has(LIST_KEY)
        || has(NEWS_CHANNEL_KEY)
        || has(STORAGE_KEY)
        || has(ROOM_STATE_KEY)
        || has(ROOM_CHAT_KEY)
        || room_conv_changed
    {
        ctrl.sync_shell(app);
        ctrl.wake_clock();
    }
    if has(BADGE_KEY) {
        ctrl.sync_badge(app);
    }
    if has(DOCK_KEY) {
        ctrl.sync_dock(app);
    }
    if has(LIST_KEY) || has(NEWS_CHANNEL_KEY) {
        ctrl.sync_list(app);
    }
    if has(LOGIN_KEY) || has(PROVIDER_KEY) {
        ctrl.sync_relogin(app);
    }
    if has(DEVICES_KEY) || has(CONFIG_KEY) || has(STATUS_KEY) {
        ctrl.sync_devices(app);
        ctrl.wake_clock();
    }
    if has_people || has(STATUS_KEY) {
        ctrl.sync_people(app);
    }
    if delete_conv_changed || has(CONFIG_KEY) {
        ctrl.sync_modals(app);
    }
    if has(TOASTS_KEY) {
        ctrl.sync_toasts(app);
    }
    if has(LIST_KEY) {
        sync_all_times(app, &ctrl.time_family, now);
    } else {
        for key in keys {
            if let Some(id) = key.strip_prefix(CONV_FAMILY) {
                sync_conv_time(app, &ctrl.time_family, id, now);
            }
        }
        if has(NEWS_CHANNEL_KEY) || has(NEWS_FEED_KEY) {
            sync_news_times(app, &ctrl.time_family, now);
        }
        if has(SEARCH_KEY) {
            sync_search_times(app, &ctrl.time_family, now);
        }
    }
}
