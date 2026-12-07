use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::{App, Slice, Store};
use scd_wallpaper::{
    CURRENT_SEARCH_KEY, STATE_KEY, SearchError, SearchStatus, WallpaperCategory, WallpaperHandle,
    WallpaperHit, WallpaperSearchQuery, WallpaperSearchState, WallpaperSource, WallpaperSourceCaps,
    WallpaperState,
};
use serde::{Deserialize, Serialize};
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::ui_collection::helpers::set_if_changed;

pub const UI_APPEARANCE_WALLPAPER_SEARCH_KEY: &str = "ui.appearance_wallpaper_search";

const SEARCH_DEBOUNCE_MS: u64 = 360;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceWallpaperSearchView {
    pub open: bool,
    pub source: WallpaperSource,
    pub query: String,
    pub category: WallpaperCategory,
    pub color: Option<String>,
    pub adult: bool,
    pub caps: WallpaperSourceCaps,
    pub key_set: bool,
    pub adult_needs_key: bool,
    pub adult_live: bool,
    pub status: Option<SearchStatus>,
    pub items: Vec<WallpaperHit>,
    pub cursor: Option<String>,
    pub error: Option<SearchError>,
}

impl Default for AppearanceWallpaperSearchView {
    fn default() -> Self {
        let source = WallpaperSource::Wallhaven;
        Self {
            open: false,
            source,
            query: String::new(),
            category: WallpaperCategory::Anime,
            color: None,
            adult: false,
            caps: source.caps(),
            key_set: false,
            adult_needs_key: false,
            adult_live: false,
            status: None,
            items: Vec::new(),
            cursor: None,
            error: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum WallpaperSearchAction {
    SetOpen { open: bool },
    SetSource { source: WallpaperSource },
    SetQuery { query: String },
    SetCategory { category: WallpaperCategory },
    SetColor { color: Option<String> },
    ToggleAdult,
    Submit,
    LoadMore,
}

struct FormState {
    open: bool,
    source: WallpaperSource,
    query: String,
    category: WallpaperCategory,
    color: Option<String>,
    adult: bool,
    last_key_set: bool,
    has_searched: bool,
    debounce: Option<AbortHandle>,
    slice: Option<Slice<AppearanceWallpaperSearchView>>,
}

impl Default for FormState {
    fn default() -> Self {
        Self {
            open: false,
            source: WallpaperSource::Wallhaven,
            query: String::new(),
            category: WallpaperCategory::Anime,
            color: None,
            adult: false,
            last_key_set: false,
            has_searched: false,
            debounce: None,
            slice: None,
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct WallpaperSearchController {
    inner: Arc<Mutex<FormState>>,
}

impl WallpaperSearchController {
    pub(crate) fn attach(&self, slice: Slice<AppearanceWallpaperSearchView>) {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .slice = Some(slice);
    }

    pub(crate) fn on_store_change(&self, app: &App) {
        let key_set = read_key_set(app.store());
        let trigger = {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            let changed = key_set != guard.last_key_set;
            guard.last_key_set = key_set;
            changed && guard.open && guard.source.caps().adult_needs_key && guard.adult
        };
        self.publish(app);
        if trigger {
            self.spawn_search(app, false, None);
        }
    }

    pub(crate) fn apply(&self, app: &App, action: WallpaperSearchAction) {
        match action {
            WallpaperSearchAction::SetOpen { open } => {
                let run = {
                    let mut g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
                    abort_debounce(&mut g);
                    g.open = open;
                    open && !g.has_searched
                };
                self.publish(app);
                if run {
                    self.spawn_search(app, false, None);
                }
            }
            WallpaperSearchAction::SetSource { source } => {
                self.apply_now(app, |g| g.source = source)
            }
            WallpaperSearchAction::SetCategory { category } => {
                self.apply_now(app, |g| g.category = category)
            }
            WallpaperSearchAction::SetColor { color } => self.apply_now(app, |g| g.color = color),
            WallpaperSearchAction::ToggleAdult => self.apply_now(app, |g| g.adult = !g.adult),
            WallpaperSearchAction::Submit => self.apply_now(app, |_| {}),
            WallpaperSearchAction::SetQuery { query } => self.apply_query(app, query),
            WallpaperSearchAction::LoadMore => {
                let cursor = read_search(app.store()).and_then(|s| {
                    (s.status != SearchStatus::Loading)
                        .then_some(s.cursor)
                        .flatten()
                });
                let open = self.edit_form(|_| {});
                if open && let Some(cursor) = cursor {
                    self.spawn_search(app, true, Some(cursor));
                }
            }
        }
    }

    pub(crate) fn publish(&self, app: &App) {
        let key_set = read_key_set(app.store());
        let search = read_search(app.store());
        let (view, slice) = {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            guard.last_key_set = key_set;
            let caps = guard.source.caps();
            let adult_needs_key = caps.adult_needs_key && guard.adult && !key_set;
            let adult_live = caps.adult && guard.adult && (!caps.adult_needs_key || key_set);
            let (status, items, cursor, error) = match search {
                Some(s) => (Some(s.status), s.items, s.cursor, s.error),
                None => (None, Vec::new(), None, None),
            };
            let view = AppearanceWallpaperSearchView {
                open: guard.open,
                source: guard.source,
                query: guard.query.clone(),
                category: guard.category,
                color: guard.color.clone(),
                adult: guard.adult,
                caps,
                key_set,
                adult_needs_key,
                adult_live,
                status,
                items,
                cursor,
                error,
            };
            (view, guard.slice.clone())
        };
        if let Some(slice) = slice {
            set_if_changed(&slice, view);
        }
    }

    fn apply_now(&self, app: &App, f: impl FnOnce(&mut FormState)) {
        let open = self.edit_form(f);
        self.publish(app);
        if open {
            self.spawn_search(app, false, None);
        }
    }

    fn apply_query(&self, app: &App, query: String) {
        let (open, immediate) = {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            abort_debounce(&mut guard);
            guard.query = query;
            (guard.open, guard.query.trim().is_empty())
        };
        if !open {
            return;
        }
        if immediate {
            self.publish(app);
            self.spawn_search(app, false, None);
            return;
        }
        let ctrl = self.clone();
        let app_bg = app.clone();
        let handle = app
            .runtime()
            .spawn(async move {
                tokio::time::sleep(Duration::from_millis(SEARCH_DEBOUNCE_MS)).await;
                ctrl.spawn_search(&app_bg, false, None);
            })
            .abort_handle();
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        abort_debounce(&mut guard);
        guard.debounce = Some(handle);
    }

    fn edit_form(&self, f: impl FnOnce(&mut FormState)) -> bool {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        abort_debounce(&mut guard);
        f(&mut guard);
        guard.open
    }

    fn spawn_search(&self, app: &App, append: bool, cursor: Option<String>) {
        let key_set = read_key_set(app.store());
        let query = {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            guard.has_searched = true;
            let caps = guard.source.caps();
            let adult_live = caps.adult && guard.adult && (!caps.adult_needs_key || key_set);
            WallpaperSearchQuery {
                source: guard.source,
                query: guard.query.trim().to_owned(),
                category: caps.category.then_some(guard.category),
                color: caps.color.then(|| guard.color.clone()).flatten(),
                adult: adult_live,
            }
        };
        let wallpaper = app.state::<WallpaperHandle>().clone();
        app.runtime().spawn(async move {
            let _ = wallpaper.search(query, cursor, append).await;
        });
    }
}

pub(crate) fn is_wallpaper_search_key(key: &str) -> bool {
    matches!(key, STATE_KEY | CURRENT_SEARCH_KEY)
}

fn abort_debounce(guard: &mut FormState) {
    if let Some(handle) = guard.debounce.take() {
        handle.abort();
    }
}

fn read_key_set(store: &Store) -> bool {
    store
        .get(STATE_KEY)
        .and_then(|s| serde_json::from_value::<WallpaperState>((*s.value).clone()).ok())
        .is_some_and(|w| w.wallhaven_key_set)
}

fn read_search(store: &Store) -> Option<WallpaperSearchState> {
    store
        .get(CURRENT_SEARCH_KEY)
        .and_then(|s| {
            serde_json::from_value::<Option<WallpaperSearchState>>((*s.value).clone()).ok()
        })
        .flatten()
}
