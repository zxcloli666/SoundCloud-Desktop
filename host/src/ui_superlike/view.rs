use super::{SuperlikeLimitView, SuperlikeSlotItem};
use crate::ui_library::display::read_track_item;
use crate::ui_library::layout::{CountsSnap, read_list, read_slice};
use sc_app::Store;
use sc_library::{COUNTS_KEY, ListKey};

pub(super) fn quota_state(store: &Store) -> Option<(u32, u32, u32)> {
    let quota = read_slice::<CountsSnap>(store, COUNTS_KEY).superlikes?;
    let limit = quota.limit?;
    let to_free = quota.used.saturating_sub(limit).saturating_add(1).max(1);
    Some((limit, quota.used, to_free))
}

pub(super) fn build_view(
    store: &Store,
    wanted_urn: Option<String>,
    busy_urn: Option<String>,
) -> SuperlikeLimitView {
    let Some(wanted) = wanted_urn else {
        return SuperlikeLimitView::default();
    };
    let quota = quota_state(store);
    let (limit, used, to_free) = quota.unwrap_or((0, 0, 0));
    let list = read_list(store, &ListKey::Superlikes);
    let slots = list
        .items
        .iter()
        .map(|urn| {
            let item = read_track_item(store, urn, false);
            SuperlikeSlotItem {
                urn: urn.clone(),
                title: item.title,
                cover_raw: item.cover_raw,
            }
        })
        .collect();
    SuperlikeLimitView {
        open: true,
        wanted_urn: Some(wanted),
        limit,
        used,
        to_free,
        loading: quota.is_none() || list.loading,
        busy_urn,
        slots,
    }
}
