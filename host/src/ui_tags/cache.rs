use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::{UserTagView, normalize_user_id};

pub const TAG_CACHE_TTL: Duration = Duration::from_secs(90);
const MAX_CACHE_ENTRIES: usize = 4096;

#[derive(Default)]
struct CacheInner {
    fetched_at: HashMap<String, Instant>,
    in_flight: HashSet<String>,
}

#[derive(Clone, Default)]
pub struct TagsCache {
    inner: Arc<Mutex<CacheInner>>,
}

pub struct InFlightGuard {
    cache: TagsCache,
    ids: Vec<String>,
}

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        if self.ids.is_empty() {
            return;
        }
        let mut guard = self
            .cache
            .inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        for id in &self.ids {
            guard.in_flight.remove(id);
        }
    }
}

impl TagsCache {
    pub fn begin_fetch(
        &self,
        urns: &[String],
        now: Instant,
        limit: usize,
    ) -> (Vec<String>, InFlightGuard) {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let mut seen = HashSet::new();
        let mut chosen = Vec::new();
        for urn in urns {
            if chosen.len() >= limit {
                break;
            }
            let id = normalize_user_id(urn);
            if id.is_empty() || !seen.insert(id.clone()) || guard.in_flight.contains(&id) {
                continue;
            }
            let is_fresh = guard
                .fetched_at
                .get(&id)
                .is_some_and(|ts| now.saturating_duration_since(*ts) < TAG_CACHE_TTL);
            if is_fresh {
                continue;
            }
            guard.in_flight.insert(id.clone());
            chosen.push(id);
        }
        let in_flight = InFlightGuard {
            cache: self.clone(),
            ids: chosen.clone(),
        };
        (chosen, in_flight)
    }

    pub fn fresh_mask(&self, ids: &[String], started_at: Instant) -> HashSet<String> {
        let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        ids.iter()
            .filter(|id| {
                guard
                    .fetched_at
                    .get(id.as_str())
                    .is_some_and(|ts| *ts >= started_at)
            })
            .cloned()
            .collect()
    }

    pub fn mark_fresh(&self, ids: impl IntoIterator<Item = String>, now: Instant) {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        for id in ids {
            if !id.is_empty() {
                guard.fetched_at.insert(id, now);
            }
        }
        if guard.fetched_at.len() > MAX_CACHE_ENTRIES {
            guard
                .fetched_at
                .retain(|_, ts| now.saturating_duration_since(*ts) < TAG_CACHE_TTL);
        }
    }
}

pub(crate) fn normalize_tag(mut tag: UserTagView) -> Option<UserTagView> {
    let label = tag.custom_label.as_deref()?.trim();
    if label.is_empty() {
        return None;
    }
    tag.role = None;
    tag.custom_label = Some(label.to_owned());
    Some(tag)
}

pub(crate) fn apply_batch(
    current: &mut BTreeMap<String, UserTagView>,
    requested: &[String],
    fetched: HashMap<String, UserTagView>,
    skip: &HashSet<String>,
) -> bool {
    let mut normalized = HashMap::with_capacity(fetched.len());
    for (urn, tag) in fetched {
        let id = normalize_user_id(&urn);
        if id.is_empty() {
            continue;
        }
        if let Some(clean) = normalize_tag(tag) {
            normalized.insert(id, clean);
        }
    }

    let mut changed = false;
    for id in requested {
        if skip.contains(id) {
            continue;
        }
        match normalized.remove(id) {
            Some(tag) => {
                if current.get(id) != Some(&tag) {
                    current.insert(id.clone(), tag);
                    changed = true;
                }
            }
            None => {
                if current.remove(id).is_some() {
                    changed = true;
                }
            }
        }
    }
    changed
}

pub(crate) fn apply_entries(
    current: &mut BTreeMap<String, UserTagView>,
    entries: &[(String, Option<UserTagView>)],
) -> bool {
    let mut changed = false;
    for (id, tag) in entries {
        if id.is_empty() {
            continue;
        }
        match tag.clone().and_then(normalize_tag) {
            Some(clean) => {
                if current.get(id) != Some(&clean) {
                    current.insert(id.clone(), clean);
                    changed = true;
                }
            }
            None => {
                if current.remove(id).is_some() {
                    changed = true;
                }
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_tags::TagRole;

    fn sample_tag(urn: &str, label: Option<&str>, role: Option<TagRole>) -> UserTagView {
        UserTagView {
            user_urn: urn.to_owned(),
            role,
            custom_label: label.map(str::to_owned),
            gradient: Some("aurora".to_owned()),
            style: None,
            active_tag_id: None,
        }
    }

    #[test]
    fn begin_fetch_respects_ttl_dedup_and_in_flight() {
        let cache = TagsCache::default();
        let t0 = Instant::now();
        let urns = vec![
            "soundcloud:users:1".to_owned(),
            "1".to_owned(),
            "soundcloud:users:2".to_owned(),
            " ".to_owned(),
        ];

        let (batch1, guard1) = cache.begin_fetch(&urns, t0, 100);
        assert_eq!(batch1, vec!["1".to_owned(), "2".to_owned()]);

        let (while_in_flight, _guard2) = cache.begin_fetch(&urns, t0, 100);
        assert!(while_in_flight.is_empty());

        drop(guard1);
        cache.mark_fresh(batch1, t0);

        let t_fresh = t0 + Duration::from_secs(89);
        let (still_fresh, _) = cache.begin_fetch(&urns, t_fresh, 100);
        assert!(still_fresh.is_empty());

        let t_expired = t0 + TAG_CACHE_TTL;
        let (expired, _) = cache.begin_fetch(&urns, t_expired, 100);
        assert_eq!(expired, vec!["1".to_owned(), "2".to_owned()]);
    }

    #[test]
    fn apply_batch_updates_removes_and_strips_roles() {
        let mut current = BTreeMap::new();
        current.insert("1".to_owned(), sample_tag("1", Some("Old"), None));
        current.insert("2".to_owned(), sample_tag("2", Some("Keep"), None));
        current.insert("3".to_owned(), sample_tag("3", Some("Removed"), None));

        let requested = vec![
            "1".to_owned(),
            "2".to_owned(),
            "3".to_owned(),
            "4".to_owned(),
        ];
        let mut fetched = HashMap::new();
        fetched.insert(
            "soundcloud:users:1".to_owned(),
            sample_tag("1", Some("New"), Some(TagRole::Developer)),
        );
        fetched.insert("2".to_owned(), sample_tag("2", Some("Keep"), None));
        fetched.insert(
            "4".to_owned(),
            sample_tag("4", None, Some(TagRole::Moderator)),
        );

        let changed = apply_batch(&mut current, &requested, fetched, &HashSet::new());
        assert!(changed);
        assert_eq!(current.len(), 2);
        assert_eq!(current["1"].custom_label.as_deref(), Some("New"));
        assert_eq!(current["1"].role, None);
        assert_eq!(current["2"].custom_label.as_deref(), Some("Keep"));
        assert!(!current.contains_key("3"));
        assert!(!current.contains_key("4"));

        let mut same = HashMap::new();
        same.insert("1".to_owned(), sample_tag("1", Some("New"), None));
        same.insert("2".to_owned(), sample_tag("2", Some("Keep"), None));
        assert!(!apply_batch(
            &mut current,
            &requested,
            same,
            &HashSet::new()
        ));
    }

    #[test]
    fn apply_batch_skips_newer_concurrent_updates() {
        let cache = TagsCache::default();
        let started = Instant::now();
        let later = started + Duration::from_millis(50);
        cache.mark_fresh(vec!["1".to_owned()], later);

        let requested = vec!["1".to_owned(), "2".to_owned()];
        let skip = cache.fresh_mask(&requested, started);
        assert!(skip.contains("1"));
        assert!(!skip.contains("2"));

        let mut current = BTreeMap::new();
        current.insert("1".to_owned(), sample_tag("1", Some("FreshPick"), None));
        current.insert("2".to_owned(), sample_tag("2", Some("Stale"), None));

        let changed = apply_batch(&mut current, &requested, HashMap::new(), &skip);
        assert!(changed);
        assert_eq!(current["1"].custom_label.as_deref(), Some("FreshPick"));
        assert!(!current.contains_key("2"));
    }

    #[test]
    fn apply_entries_inserts_updates_and_removes() {
        let mut current = BTreeMap::new();
        current.insert("10".to_owned(), sample_tag("10", Some("Old"), None));

        let entries = vec![
            ("10".to_owned(), None),
            (
                "20".to_owned(),
                Some(sample_tag("20", Some("Dev"), Some(TagRole::Admin))),
            ),
            (
                "30".to_owned(),
                Some(sample_tag("30", Some("   "), Some(TagRole::Developer))),
            ),
        ];
        assert!(apply_entries(&mut current, &entries));
        assert!(!current.contains_key("10"));
        assert_eq!(current["20"].custom_label.as_deref(), Some("Dev"));
        assert_eq!(current["20"].role, None);
        assert!(!current.contains_key("30"));
    }
}
