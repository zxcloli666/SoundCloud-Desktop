use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::Store;
use sc_chat::{DEVICE_AGE_RULE_MS, Device, DeviceStatus, Millis, UserRef};
use sc_chat_app::{CONFIG_KEY, ChatCaps, ChatDevices, ChatState, DEVICES_KEY, STATUS_KEY};
use sc_library::{ListKey, SearchSource, StripKind};
use sc_model::UserProfile;
use serde::Deserialize;

use super::build::read_slice;
use super::state::LocalState;
use super::time::{added_time, countdown, ring_progress_milli, seen_time};
use super::types::{
    ChatConfirmerView, ChatDeviceAlertView, ChatDeviceHint, ChatDeviceRowView, ChatDevicesUiView,
    ChatHistoryBannerView, ChatPeopleUiView,
};

const DEVICES_MAX_DEFAULT: u32 = 10;
const PEOPLE_SEARCH_MIN: usize = 2;

pub(crate) fn now_ms() -> Millis {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn is_waiting(device: &Device, now: Millis) -> bool {
    device.status == DeviceStatus::Active
        && !device.history_unlocked
        && !device.current
        && now < device.created_at + DEVICE_AGE_RULE_MS
}

fn rank(device: &Device, now: Millis) -> u8 {
    if device.current {
        0
    } else if is_waiting(device, now) {
        1
    } else if device.status == DeviceStatus::Active {
        2
    } else {
        3
    }
}

fn grown_at(me: &Device) -> Millis {
    me.created_at + DEVICE_AGE_RULE_MS
}

fn confirm_hint(device: &Device, me: Option<&Device>, now: Millis) -> Option<ChatDeviceHint> {
    if device.actions.confirm {
        return None;
    }
    let me = me?;
    if now < grown_at(me) {
        return Some(ChatDeviceHint::TooYoung);
    }
    if device.created_at <= me.created_at {
        return Some(ChatDeviceHint::OlderThanMe);
    }
    Some(ChatDeviceHint::NeedOlder)
}

fn remove_hint(device: &Device, me: Option<&Device>, now: Millis) -> Option<ChatDeviceHint> {
    if device.actions.remove {
        return None;
    }
    let me = me?;
    if now < grown_at(me) {
        return Some(ChatDeviceHint::TooYoung);
    }
    None
}

fn can_confirm_me(device: &Device, me: &Device, now: Millis) -> bool {
    !device.current
        && device.status == DeviceStatus::Active
        && device.created_at < me.created_at
        && now - device.created_at >= DEVICE_AGE_RULE_MS
}

pub(crate) fn build_devices(store: &Store, local: &LocalState, now: Millis) -> ChatDevicesUiView {
    let raw = read_slice::<ChatDevices>(store, DEVICES_KEY);
    let caps = read_slice::<Option<ChatCaps>>(store, CONFIG_KEY).flatten();
    let status = read_slice::<ChatState>(store, STATUS_KEY).unwrap_or_default();
    let max_devices = caps.map_or(DEVICES_MAX_DEFAULT, |c| c.devices_max);

    let loaded = raw.is_some();
    let devices_slice = raw.unwrap_or_default();
    let mut sorted = devices_slice.list.clone();
    sorted.sort_by(|a, b| {
        rank(a, now)
            .cmp(&rank(b, now))
            .then_with(|| b.last_seen_at.cmp(&a.last_seen_at))
    });

    let me = sorted.iter().find(|d| d.current).cloned();
    let active_count = sorted
        .iter()
        .filter(|d| d.status == DeviceStatus::Active)
        .count() as u32;
    let older_than_me = me.as_ref().is_some_and(|cur| {
        sorted
            .iter()
            .any(|d| d.status == DeviceStatus::Active && d.created_at < cur.created_at)
    });
    let young = me.as_ref().and_then(|cur| {
        let ready_at = grown_at(cur);
        (older_than_me && ready_at > now).then(|| countdown(ready_at, DEVICE_AGE_RULE_MS, now))
    });

    let history_locked = status.history.locked.then_some(()).and_then(|_| {
        let unlocks_at = status.history.unlocks_at?;
        if unlocks_at <= now {
            return None;
        }
        let confirmers: Vec<ChatConfirmerView> = me
            .as_ref()
            .map(|cur| {
                sorted
                    .iter()
                    .filter(|d| can_confirm_me(d, cur, now))
                    .take(3)
                    .map(|d| ChatConfirmerView {
                        id: d.id.to_string(),
                        name: d.name.clone(),
                        platform: d.platform.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let alone = loaded && confirmers.is_empty();
        Some(ChatHistoryBannerView {
            unlocks_at,
            alone,
            confirmers,
            countdown: countdown(unlocks_at, DEVICE_AGE_RULE_MS, now),
        })
    });

    let alert = if local.alert.outcome.is_some()
        && let Some(device) = local.alert.device.clone()
    {
        let opens_at = device.created_at + DEVICE_AGE_RULE_MS;
        let waiting = opens_at > now && !device.history_unlocked;
        Some(ChatDeviceAlertView {
            opens_at,
            waiting,
            progress_milli: ring_progress_milli(device.created_at, now),
            added: added_time(device.created_at, now),
            countdown: waiting.then(|| countdown(opens_at, DEVICE_AGE_RULE_MS, now)),
            busy: None,
            outcome: local.alert.outcome,
            error: None,
            device,
            queued: (devices_slice.alerts.len() as u32).max(1),
        })
    } else {
        devices_slice.alerts.first().and_then(|head| {
            let device = devices_slice.list.iter().find(|d| d.id == head.id)?.clone();
            let id = device.id.to_string();
            let opens_at = device.created_at + DEVICE_AGE_RULE_MS;
            let waiting = opens_at > now && !device.history_unlocked;
            let matching = local.alert.device_id.as_deref() == Some(id.as_str());
            Some(ChatDeviceAlertView {
                opens_at,
                waiting,
                progress_milli: ring_progress_milli(device.created_at, now),
                added: added_time(device.created_at, now),
                countdown: waiting.then(|| countdown(opens_at, DEVICE_AGE_RULE_MS, now)),
                busy: if matching { local.alert.busy } else { None },
                outcome: if matching { local.alert.outcome } else { None },
                error: if matching { local.alert.error } else { None },
                device,
                queued: devices_slice.alerts.len() as u32,
            })
        })
    };

    let rows = sorted
        .into_iter()
        .map(|device| {
            let waiting = is_waiting(&device, now);
            let opens_at = device.created_at + DEVICE_AGE_RULE_MS;
            let progress_milli = ring_progress_milli(device.created_at, now);
            let seen = seen_time(device.last_seen_at, now, device.current);
            let c_hint = confirm_hint(&device, me.as_ref(), now);
            let r_hint = remove_hint(&device, me.as_ref(), now);
            ChatDeviceRowView {
                device,
                waiting,
                opens_at,
                progress_milli,
                seen,
                confirm_hint: c_hint,
                remove_hint: r_hint,
            }
        })
        .collect();

    ChatDevicesUiView {
        loaded,
        load_failed: local.devices_load_failed,
        devices: rows,
        active_count,
        max_devices,
        young,
        history_locked,
        alert,
        busy_device: local.devices_busy_id.clone(),
        busy_kind: local.devices_busy_kind,
        action_error: local.devices_error,
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case", default)]
struct PeopleListSlice {
    items: Vec<String>,
    loading: bool,
}

pub(crate) fn people_list_key(query: &str) -> ListKey {
    let trimmed = query.trim();
    if trimmed.chars().count() >= PEOPLE_SEARCH_MIN {
        ListKey::SearchStrip {
            source: SearchSource::Soundcloud,
            kind: StripKind::Users,
            q: trimmed.to_owned(),
        }
    } else {
        ListKey::Followings
    }
}

pub(crate) fn build_people(store: &Store, query: &str) -> ChatPeopleUiView {
    let trimmed = query.trim();
    let searching = trimmed.chars().count() >= PEOPLE_SEARCH_MIN;
    let key = people_list_key(trimmed);
    let my_id = read_slice::<ChatState>(store, STATUS_KEY).and_then(|s| s.user);
    let list = read_slice::<PeopleListSlice>(store, &key.family_key());

    let (loading, items) = match list {
        Some(view) => {
            let mut users = Vec::new();
            for urn in view.items.iter().take(50) {
                let Some(profile) = read_slice::<UserProfile>(store, &format!("user:{urn}")) else {
                    continue;
                };
                let id = profile
                    .user
                    .urn
                    .rsplit(':')
                    .next()
                    .filter(|part| !part.is_empty())
                    .map(str::to_owned)
                    .unwrap_or_else(|| profile.user.id.to_string());
                if my_id.as_deref() == Some(id.as_str()) {
                    continue;
                }
                users.push(UserRef {
                    id,
                    name: profile.user.username,
                    avatar_url: profile.user.avatar_url,
                    permalink: profile.user.permalink_url.or(profile.permalink),
                });
            }
            (view.loading && users.is_empty(), users)
        }
        None => (false, Vec::new()),
    };

    ChatPeopleUiView {
        query: query.to_owned(),
        searching,
        loading,
        items,
    }
}
