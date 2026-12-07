use sc_app::Store;
use sc_chat::{ConversationKind, Millis};
use sc_chat_app::{
    CONFIG_KEY, CONV_FAMILY, ChatCaps, ChatConv, ChatStorage, ChatStorageOutcome, STORAGE_KEY,
};

use crate::ui_chat::build::read_slice;

use super::state::MediaLocalState;
use super::types::{
    ChatRingTone, ChatStorageConvRowView, ChatStorageItemsView, ChatStorageMeterView,
    ChatStorageMode, ChatStorageOriginView, ChatStorageOutcomeView, ChatStorageSummaryView,
    ChatStorageUndoView,
};
use super::types_storage::{cooldown_left_s, is_rate_limit, storage_error_code};

const WARM_FROM: f64 = 0.7;
const USAGE_INITIAL_SHOWN: usize = 5;

pub(crate) fn quota_metrics(used: u64, quota: u64) -> (u64, u16, u8, ChatRingTone, u8, bool) {
    let free = quota.saturating_sub(used);
    let full = quota > 0 && used >= quota;
    let share = if quota == 0 {
        if used > 0 { 1.0 } else { 0.0 }
    } else {
        (used as f64 / quota as f64).clamp(0.0, 1.0)
    };
    let share_milli = (share * 1000.0).round() as u16;
    let pct = (share * 100.0).round() as u8;
    let (tone, heat) = if full {
        (ChatRingTone::Bad, 100)
    } else if share < WARM_FROM {
        (ChatRingTone::Mint, 0)
    } else {
        let heat = (((share - WARM_FROM) / (1.0 - WARM_FROM)) * 85.0)
            .round()
            .clamp(0.0, 85.0) as u8;
        (ChatRingTone::Warm, heat)
    };
    (free, share_milli, pct, tone, heat, full)
}

pub(crate) fn build_storage_meter(store: &Store) -> ChatStorageMeterView {
    let caps = read_slice::<Option<ChatCaps>>(store, CONFIG_KEY).flatten();
    let storage = read_slice::<ChatStorage>(store, STORAGE_KEY).unwrap_or_default();
    let Some(caps) = caps else {
        return ChatStorageMeterView::default();
    };
    let (used, quota, files) = if storage.usage_loaded {
        (storage.used, storage.quota, Some(storage.files))
    } else {
        (caps.media.used, caps.media.quota, None)
    };
    let (free, share_milli, pct, ring_tone, ring_heat, full) = quota_metrics(used, quota);
    ChatStorageMeterView {
        enabled: caps.media.enabled || caps.media.quota > 0 || storage.usage_loaded,
        star: caps.media.star,
        used,
        quota,
        free,
        share_milli,
        pct,
        ring_tone,
        ring_heat,
        full,
        files,
    }
}

pub(crate) fn build_storage_summary(
    store: &Store,
    local: &mut MediaLocalState,
    now: Millis,
) -> ChatStorageSummaryView {
    let caps = read_slice::<Option<ChatCaps>>(store, CONFIG_KEY).flatten();
    let storage = read_slice::<ChatStorage>(store, STORAGE_KEY).unwrap_or_default();
    let star = caps.as_ref().map_or(storage.star, |c| c.media.star);
    let restore_window_s = caps
        .as_ref()
        .map(|c| c.media.restore_window_s)
        .filter(|w| *w > 0)
        .unwrap_or(if storage.restore_window_s > 0 {
            storage.restore_window_s
        } else {
            15
        });

    let usage_error = storage.usage_error.as_ref().map(storage_error_code);
    let items_error = storage.items_error.as_ref().map(storage_error_code);
    let items_settled = storage.items_loaded || items_error.is_some();
    let nothing = storage.usage_loaded
        && storage.files == 0
        && storage.reserved == 0
        && storage.items.is_empty();

    let mode = if !storage.usage_loaded && usage_error.is_some() {
        ChatStorageMode::Error
    } else if storage.usage_loaded && !star && nothing && items_settled {
        ChatStorageMode::Locked
    } else if storage.usage_loaded && (star || !nothing || items_settled) {
        ChatStorageMode::Full
    } else {
        ChatStorageMode::Loading
    };

    let (free, share_milli, pct, ring_tone, ring_heat, full) =
        quota_metrics(storage.used, storage.quota);
    let bytes_base = storage.used.saturating_sub(storage.reserved);

    let all_conversations: Vec<ChatStorageConvRowView> = storage
        .conversations
        .iter()
        .map(|row| {
            let id = row.id.to_string();
            let conv = read_slice::<ChatConv>(store, &format!("{CONV_FAMILY}{id}"));
            let share_milli = if bytes_base > 0 {
                let raw = (row.bytes as f64 / bytes_base as f64).clamp(0.02, 1.0);
                (raw * 1000.0).round() as u16
            } else {
                0
            };
            ChatStorageConvRowView {
                id,
                title: conv.as_ref().and_then(|c| c.title.clone()),
                kind: conv.as_ref().map_or(ConversationKind::Group, |c| c.kind),
                avatar: conv.and_then(|c| c.avatar),
                bytes: row.bytes,
                files: row.files,
                gone: row.gone,
                share_milli,
                active: storage.conv == Some(row.id),
            }
        })
        .collect();
    let usage_hidden_count = all_conversations.len().saturating_sub(USAGE_INITIAL_SHOWN) as u32;
    let usage_expanded = local.usage_expanded && usage_hidden_count > 0;
    let conversations = if usage_expanded {
        all_conversations
    } else {
        all_conversations
            .into_iter()
            .take(USAGE_INITIAL_SHOWN)
            .collect()
    };

    let origin = storage.conv.map(|cid| {
        let id = cid.to_string();
        let conv = read_slice::<ChatConv>(store, &format!("{CONV_FAMILY}{id}"));
        let gone = storage
            .conversations
            .iter()
            .find(|c| c.id == cid)
            .is_some_and(|c| c.gone);
        ChatStorageOriginView {
            id,
            title: conv.as_ref().and_then(|c| c.title.clone()),
            kind: conv.as_ref().map_or(ConversationKind::Group, |c| c.kind),
            avatar: conv.and_then(|c| c.avatar),
            gone,
        }
    });

    let mut selected_bytes = 0u64;
    let mut selected_count = 0u32;
    for item in &storage.items {
        if local.picked.contains(&item.id) {
            selected_count += 1;
            selected_bytes = selected_bytes.saturating_add(item.bytes);
        }
    }
    let has_items = !storage.items.is_empty();
    let all_selected = has_items && selected_count as usize >= storage.items.len();

    if storage.undo_until != local.last_undo_until {
        local.last_undo_until = storage.undo_until;
        if storage.undo_until.is_some() {
            local.undo_key += 1;
        }
    }
    let undo = storage.undo_until.and_then(|until| {
        if storage.undo_count == 0 {
            return None;
        }
        let started = storage
            .undo_started_at
            .unwrap_or_else(|| until - Millis::from(restore_window_s) * 1000);
        let total_ms = u64::try_from(until.saturating_sub(started))
            .unwrap_or(15_000)
            .max(1);
        let left_ms = u64::try_from(until.saturating_sub(now)).unwrap_or(0);
        let left_s = left_ms.div_ceil(1000) as u32;
        Some(ChatStorageUndoView {
            key: local.undo_key,
            count: storage.undo_count,
            freed: storage.undo_bytes,
            total_ms,
            left_ms,
            left_s,
            restoring: storage.restoring,
            error: storage.undo_error.as_ref().map(storage_error_code),
            quota_used: storage.undo_quota_used,
            quota_limit: storage.undo_quota_limit,
        })
    });

    let outcome = storage.undo_outcome.as_ref().map(|o| match o {
        ChatStorageOutcome::Restored { restored, missed } => ChatStorageOutcomeView::Restored {
            restored: *restored,
            missed: *missed,
        },
        ChatStorageOutcome::Quota { used, quota } => ChatStorageOutcomeView::Quota {
            used: *used,
            quota: *quota,
        },
        ChatStorageOutcome::Failed { error } => ChatStorageOutcomeView::Failed {
            code: storage_error_code(error),
        },
    });

    let anything = storage.files > 0 || storage.reserved > 0 || has_items;
    let more_error = has_items && items_error.is_some();

    ChatStorageSummaryView {
        mode,
        lapsed: !star,
        used: storage.used,
        reserved: storage.reserved,
        quota: storage.quota,
        free,
        share_milli,
        pct,
        ring_tone,
        ring_heat,
        full,
        files: storage.files,
        anything,
        star,
        restore_window_s,
        conversations,
        usage_expanded,
        usage_hidden_count,
        order: storage.order,
        origin,
        selected_count,
        selected_bytes,
        all_selected,
        has_items,
        selecting: selected_count > 0,
        usage_error,
        usage_rate_limited: is_rate_limit(usage_error),
        usage_cooldown_left_s: cooldown_left_s(local.usage_cooldown_until, now),
        items_error,
        items_rate_limited: is_rate_limit(items_error),
        items_cooldown_left_s: cooldown_left_s(local.items_cooldown_until, now),
        more_loading: storage.more_loading,
        more_error,
        cache_bytes: storage.cache_bytes,
        cache_loading: storage.cache_loading,
        cache_clearing: storage.cache_clearing,
        cache_freed: storage.cache_freed,
        cache_failed: storage.cache_error.is_some(),
        undo,
        outcome,
    }
}

pub(crate) fn build_storage_items(store: &Store) -> ChatStorageItemsView {
    let storage = read_slice::<ChatStorage>(store, STORAGE_KEY).unwrap_or_default();
    ChatStorageItemsView {
        items: storage.items,
        more: storage.more,
        loading: storage.loading,
        loaded: storage.items_loaded,
        filtered: storage.conv.is_some(),
    }
}
