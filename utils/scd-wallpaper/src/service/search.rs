use std::collections::HashSet;
use std::sync::PoisonError;

use crate::error::WallpaperError;
use crate::service::WallpaperService;
use crate::types::{
    SearchStatus, WallpaperHit, WallpaperSearchQuery, WallpaperSearchState, WallpaperSource,
};

const MAX_SEARCH_CACHE: usize = 16;

impl WallpaperService {
    pub(crate) async fn search(
        &self,
        query: WallpaperSearchQuery,
        cursor: Option<String>,
        append: bool,
    ) -> Result<WallpaperSearchState, WallpaperError> {
        let key = query.key();
        let api_key = match query.source {
            WallpaperSource::Wallhaven => self.desktop.wallhaven_api_key().ok().flatten(),
            _ => None,
        };
        let has_key = api_key.as_deref().is_some_and(|k| !k.trim().is_empty());
        let adult_needs_key = query.source == WallpaperSource::Wallhaven && query.adult && !has_key;
        let adult_active = match query.source {
            WallpaperSource::Wallhaven => query.adult && has_key,
            WallpaperSource::Konachan => query.adult,
            WallpaperSource::Pinterest | WallpaperSource::Safebooru => false,
        };

        let (turn, active_turn) = self.begin_search(&key);
        let existing_items = if append {
            self.search_family
                .get(&key)
                .map(|s| s.items)
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let norm_category = (query.source == WallpaperSource::Wallhaven)
            .then(|| query.category.unwrap_or_default());
        let norm_color = (query.source == WallpaperSource::Wallhaven)
            .then(|| {
                query
                    .color
                    .as_deref()
                    .map(|c| c.trim().trim_start_matches('#').to_ascii_lowercase())
                    .filter(|c| !c.is_empty())
            })
            .flatten();
        let loading = WallpaperSearchState {
            key: key.clone(),
            source: query.source,
            query: query.query.trim().to_owned(),
            category: norm_category,
            color: norm_color.clone(),
            adult: query.adult,
            items: existing_items.clone(),
            cursor: if append { cursor.clone() } else { None },
            status: SearchStatus::Loading,
            error: None,
            adult_active,
            adult_needs_key,
        };
        self.put_search_state(&key, active_turn, loading);

        let result = self
            .relay
            .search(
                &query,
                cursor.as_deref(),
                api_key.as_deref().map(String::as_str),
            )
            .await;

        if !self.is_current_search(&key, turn) {
            return Ok(self
                .search_family
                .get(&key)
                .unwrap_or(WallpaperSearchState {
                    key,
                    source: query.source,
                    query: query.query.trim().to_owned(),
                    category: norm_category,
                    color: norm_color,
                    adult: query.adult,
                    items: Vec::new(),
                    cursor: None,
                    status: SearchStatus::Ready,
                    error: None,
                    adult_active,
                    adult_needs_key,
                }));
        }

        match result {
            Ok(page) => {
                let items = if append {
                    merge_hits(existing_items, page.items)
                } else {
                    page.items
                };
                let state = WallpaperSearchState {
                    key: key.clone(),
                    source: query.source,
                    query: query.query.trim().to_owned(),
                    category: norm_category,
                    color: norm_color,
                    adult: query.adult,
                    items,
                    cursor: page.cursor,
                    status: SearchStatus::Ready,
                    error: None,
                    adult_active,
                    adult_needs_key,
                };
                self.put_search_state(&key, active_turn, state.clone());
                Ok(state)
            }
            Err(error) => {
                let state = WallpaperSearchState {
                    key: key.clone(),
                    source: query.source,
                    query: query.query.trim().to_owned(),
                    category: norm_category,
                    color: norm_color,
                    adult: query.adult,
                    items: if append { existing_items } else { Vec::new() },
                    cursor: if append { cursor } else { None },
                    status: SearchStatus::Error,
                    error: Some(error.search_error()),
                    adult_active,
                    adult_needs_key,
                };
                self.put_search_state(&key, active_turn, state);
                Err(error)
            }
        }
    }

    pub(super) fn sync_current_search_key(&self, has_key: bool) {
        let Some(mut current) = self.current_search_slice.get() else {
            return;
        };
        if current.source != WallpaperSource::Wallhaven {
            return;
        }
        current.adult_active = current.adult && has_key;
        current.adult_needs_key = current.adult && !has_key;
        self.search_family.set(&current.key, current.clone());
        self.current_search_slice.set_if_changed(Some(current));
    }

    fn begin_search(&self, key: &str) -> (u64, u64) {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        inner.active_search_turn += 1;
        let active_turn = inner.active_search_turn;
        let entry = inner.search_gen.entry(key.to_owned()).or_insert(0);
        *entry += 1;
        let turn = *entry;
        if let Some(pos) = inner.search_order.iter().position(|k| k == key) {
            inner.search_order.remove(pos);
        }
        inner.search_order.push_back(key.to_owned());
        while inner.search_order.len() > MAX_SEARCH_CACHE {
            if let Some(oldest) = inner.search_order.pop_front() {
                inner.search_gen.remove(&oldest);
                self.search_family.remove(&oldest);
            }
        }
        (turn, active_turn)
    }

    fn is_current_search(&self, key: &str, turn: u64) -> bool {
        let inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        inner.search_gen.get(key).copied() == Some(turn)
    }

    fn put_search_state(&self, key: &str, active_turn: u64, state: WallpaperSearchState) {
        self.search_family.set(key, state.clone());
        let is_active = self
            .inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .active_search_turn
            == active_turn;
        if is_active {
            self.current_search_slice.set_if_changed(Some(state));
        }
    }
}

fn merge_hits(mut existing: Vec<WallpaperHit>, incoming: Vec<WallpaperHit>) -> Vec<WallpaperHit> {
    let mut seen: HashSet<String> = existing.iter().map(|h| h.id.clone()).collect();
    for hit in incoming {
        if seen.insert(hit.id.clone()) {
            existing.push(hit);
        }
    }
    existing
}
