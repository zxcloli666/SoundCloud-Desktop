use sc_app::Store;
use sc_library::ListKey;
use serde_json::Value;

use super::build_hero::{my_urn, read_track_value};
use super::build_wave::{mobile_available, track_full_duration_ms};
use super::rich_text::{
    format_relative_age, format_timestamp_ms, initials_of, now_unix_secs, parse_rich_text,
    proxy_image_url,
};
use super::types_lists::{TrackCommentItem, TrackCommentsView};
use crate::ui_collection::helpers::non_empty;
use crate::ui_library::layout::read_list;

pub fn build_comments(store: &Store, urn: &str) -> TrackCommentsView {
    let key = ListKey::Comments {
        urn: urn.to_owned(),
    };
    let list = read_list(store, &key);
    let track_val = read_track_value(store, urn);
    let total_count = track_val
        .as_ref()
        .and_then(|v| v.get("comment_count").and_then(Value::as_u64))
        .or(list.total);
    let me = my_urn(store);
    let track_owner = track_val
        .as_ref()
        .and_then(|v| non_empty(v.pointer("/user/urn").and_then(Value::as_str)));
    let track_owned = me
        .as_deref()
        .zip(track_owner.as_deref())
        .is_some_and(|(a, b)| a == b);
    let mobile = mobile_available(store);
    let max_seconds = (track_full_duration_ms(store, urn) as f64) / 1000.0;
    let now_secs = now_unix_secs();

    let mut items = Vec::with_capacity(list.items.len());
    let mut posting = false;
    for comment_urn in &list.items {
        let Some(slice) = store.get(&format!("comment:{comment_urn}")) else {
            continue;
        };
        let v = &slice.value;
        let author_urn =
            non_empty(v.pointer("/user/urn").and_then(Value::as_str)).unwrap_or_default();
        let author_name =
            non_empty(v.pointer("/user/username").and_then(Value::as_str)).unwrap_or_default();
        let author_avatar_url = non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str));
        let author_avatar_proxy = proxy_image_url(author_avatar_url.as_deref(), "small");
        let author_initials = initials_of(&author_name);
        let pending = comment_urn.starts_with("pending:comment:");
        if pending {
            posting = true;
        }
        let can_delete =
            mobile && !pending && (track_owned || me.as_deref() == Some(author_urn.as_str()));
        let body = v
            .get("body")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let body_parts = parse_rich_text(&body, max_seconds);
        let created_at = v
            .get("created_at")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let age_label = format_relative_age(&created_at, now_secs);
        let timestamp_ms = v
            .get("timestamp")
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok());
        let timestamp_label = timestamp_ms.filter(|&ms| ms > 0).map(format_timestamp_ms);
        let timestamp_sec = timestamp_ms
            .filter(|&ms| ms > 0)
            .map(|ms| f64::from(ms) / 1000.0);
        items.push(TrackCommentItem {
            urn: comment_urn.clone(),
            id: v.get("id").and_then(Value::as_i64).unwrap_or(0),
            body,
            body_parts,
            created_at,
            age_label,
            timestamp_ms,
            timestamp_label,
            timestamp_sec,
            author_urn,
            author_name,
            author_avatar_url,
            author_avatar_proxy,
            author_initials,
            can_delete,
            pending,
        });
    }

    TrackCommentsView {
        urn: Some(urn.to_owned()),
        total_count,
        loading: list.loading && items.is_empty(),
        loading_more: list.loading_more,
        posting,
        has_more: list.more,
        error: list.error_message(),
        mobile_buttons: mobile,
        max_seconds,
        items,
    }
}
