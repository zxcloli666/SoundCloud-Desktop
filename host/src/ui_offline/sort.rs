use std::cmp::Ordering;
use std::collections::HashMap;

use super::build::{OfflineEntry, bytes_of, effective_duration_ms};
use super::types::{OfflineCollectionItem, OfflineFilterMode, OfflineSortMode};

pub fn filter_collections(
    views: &[OfflineCollectionItem],
    query: &str,
) -> Vec<OfflineCollectionItem> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return views.to_vec();
    }
    views
        .iter()
        .filter(|v| v.title.to_lowercase().contains(&q) || v.author.to_lowercase().contains(&q))
        .cloned()
        .collect()
}

pub fn filter_entries(
    entries: &[OfflineEntry],
    query: &str,
    filter: OfflineFilterMode,
) -> Vec<OfflineEntry> {
    let q = query.trim().to_lowercase();
    entries
        .iter()
        .filter(|entry| {
            match filter {
                OfflineFilterMode::All => {}
                OfflineFilterMode::Cached if entry.inv.is_none() => return false,
                OfflineFilterMode::Missing if entry.inv.is_some() => return false,
                _ => {}
            }
            if q.is_empty() {
                return true;
            }
            entry.track.title.to_lowercase().contains(&q)
                || entry.track.user.username.to_lowercase().contains(&q)
        })
        .cloned()
        .collect()
}

pub fn sort_entries(
    entries: &mut [OfflineEntry],
    mode: OfflineSortMode,
    custom_order: Option<&[String]>,
) {
    match mode {
        OfflineSortMode::Custom => {
            let Some(order) = custom_order else {
                return;
            };
            let idx: HashMap<&str, usize> = order
                .iter()
                .enumerate()
                .map(|(i, u)| (u.as_str(), i))
                .collect();
            entries.sort_by(
                |a, b| match (idx.get(a.urn.as_str()), idx.get(b.urn.as_str())) {
                    (Some(ai), Some(bi)) => ai.cmp(bi),
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (None, None) => recent_key(b).cmp(&recent_key(a)),
                },
            );
        }
        OfflineSortMode::Recent => {
            entries.sort_by(|a, b| {
                recent_key(b)
                    .cmp(&recent_key(a))
                    .then_with(|| a.urn.cmp(&b.urn))
            });
        }
        OfflineSortMode::Title => {
            entries.sort_by(|a, b| {
                cmp_ci(&a.track.title, &b.track.title).then_with(|| a.urn.cmp(&b.urn))
            });
        }
        OfflineSortMode::Artist => {
            entries.sort_by(|a, b| {
                cmp_ci(&a.track.user.username, &b.track.user.username)
                    .then_with(|| cmp_ci(&a.track.title, &b.track.title))
                    .then_with(|| a.urn.cmp(&b.urn))
            });
        }
        OfflineSortMode::Duration => {
            entries.sort_by(|a, b| {
                effective_duration_ms(b)
                    .cmp(&effective_duration_ms(a))
                    .then_with(|| cmp_ci(&a.track.title, &b.track.title))
            });
        }
        OfflineSortMode::Size => {
            entries.sort_by(|a, b| {
                bytes_of(b)
                    .cmp(&bytes_of(a))
                    .then_with(|| cmp_ci(&a.track.title, &b.track.title))
            });
        }
    }
}

fn recent_key(entry: &OfflineEntry) -> u64 {
    entry.inv.as_ref().and_then(|i| i.modified_at).unwrap_or(0)
}

fn cmp_ci(a: &str, b: &str) -> Ordering {
    a.to_lowercase()
        .cmp(&b.to_lowercase())
        .then_with(|| a.cmp(b))
}
