mod actions;
mod layout_menu;
mod layouts;
mod meta;
mod themes;
mod types;
mod wallpaper_search;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::{App, Builder, Slice};
use scd_settings::{DesktopSettingsHandle, LayoutScope, clean_font_name};
use scd_themes::ThemesHandle;
use scd_wallpaper::WallpaperHandle;
use tokio::task::AbortHandle;

use crate::capabilities::Capabilities;
use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};

use self::layout_menu::{build_layout_menu_view, reset_group_of};
use self::layouts::{build_layouts_view, is_layout_key};
use self::meta::build_meta;
use self::themes::{build_themes_view, is_theme_key};
use self::wallpaper_search::{WallpaperSearchController, is_wallpaper_search_key};

pub use self::layout_menu::{
    LayoutMenuEntryView, LayoutMenuOpenArgs, LayoutMenuView, UI_LAYOUT_MENU_KEY,
};
pub use self::types::{
    AppearanceActionsView, AppearanceCustomFontNameArgs, AppearanceLayoutMoveArgs,
    AppearanceLayoutPlaceArgs, AppearanceLayoutResetGroupArgs, AppearanceLayoutToggleArgs,
    AppearanceMetaView, AppearancePickDialogArgs, AppearanceRenderModeArgs, AppearanceThemeIdArgs,
    AppearanceThemesView, AppearanceWallpaperDownloadArgs, FontMetaView, LayoutItemView,
    LayoutResetGroup, LayoutsView, PresetMetaView, SliderRange, SurfaceItemView, SurfaceLayoutView,
    ThemeCatalogItemView, UI_APPEARANCE_ACTIONS_KEY, UI_APPEARANCE_META_KEY,
    UI_APPEARANCE_THEMES_KEY, UI_LAYOUTS_KEY, WallpaperSourceMetaView,
};
pub use self::wallpaper_search::{
    AppearanceWallpaperSearchView, UI_APPEARANCE_WALLPAPER_SEARCH_KEY, WallpaperSearchAction,
};

const THEMES_STALE_MS: u64 = 10 * 60 * 1000;
const CUSTOM_FONT_DEBOUNCE_MS: u64 = 400;

pub(crate) fn on_appearance_open(app: &App) {
    if !app.drawing() {
        return;
    }
    if app.state::<Capabilities>().wallpaper {
        let wallpaper = app.state::<WallpaperHandle>().clone();
        app.runtime().spawn(async move {
            let _ = wallpaper.probe_desktop().await;
        });
    }
    let themes = app.state::<ThemesHandle>().clone();
    if themes.is_catalog_stale(THEMES_STALE_MS) {
        app.runtime().spawn(async move {
            let _ = themes.refresh(false).await;
        });
    }
}

pub struct AppearanceSlices {
    themes: Slice<AppearanceThemesView>,
    layouts: Slice<LayoutsView>,
    layout_menu: Slice<LayoutMenuView>,
    actions: Slice<AppearanceActionsView>,
    wallpaper_search: Option<Slice<AppearanceWallpaperSearchView>>,
}

#[derive(Default)]
struct ControllerState {
    open_theme_id: Option<String>,
    open_menu_scope: Option<LayoutScope>,
    font_debounce: Option<AbortHandle>,
    actions: AppearanceActionsView,
    slices: Option<AppearanceSlices>,
}

#[derive(Clone, Default)]
pub(crate) struct AppearanceController {
    inner: Arc<Mutex<ControllerState>>,
    wallpaper_search: WallpaperSearchController,
}

impl AppearanceController {
    fn attach(&self, slices: AppearanceSlices) {
        if let Some(slice) = slices.wallpaper_search.clone() {
            self.wallpaper_search.attach(slice);
        }
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .slices = Some(slices);
    }

    pub(crate) fn close_layout_menu_if_open(&self, app: &App) -> bool {
        let had = {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            guard.open_menu_scope.take().is_some()
        };
        if had {
            self.publish_layout_menu(app);
        }
        had
    }

    pub(crate) fn close_theme_if_open(&self, app: &App) -> bool {
        let had = {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            guard.open_theme_id.take().is_some()
        };
        if had {
            self.publish_themes(app);
        }
        had
    }

    pub(crate) fn set_open_theme(&self, app: &App, id: Option<String>) {
        {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            guard.open_theme_id = id;
        }
        self.publish_themes(app);
    }

    pub(crate) fn set_open_menu(&self, app: &App, scope: Option<LayoutScope>) {
        {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            guard.open_menu_scope = scope;
        }
        self.publish_layout_menu(app);
    }

    pub(crate) fn close_menu_for_group(&self, app: &App, group: LayoutResetGroup) {
        let matched = {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            if guard
                .open_menu_scope
                .is_some_and(|s| reset_group_of(s) == group)
            {
                guard.open_menu_scope = None;
                true
            } else {
                false
            }
        };
        if matched {
            self.publish_layout_menu(app);
        }
    }

    pub(crate) fn set_custom_font_name(&self, app: &App, raw: String, immediate: bool) {
        let clean = clean_font_name(&raw);
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(handle) = guard.font_debounce.take() {
            handle.abort();
        }
        if immediate {
            drop(guard);
            apply_custom_font_name(app, clean);
            return;
        }
        let app_bg = app.clone();
        let handle = app
            .runtime()
            .spawn(async move {
                tokio::time::sleep(Duration::from_millis(CUSTOM_FONT_DEBOUNCE_MS)).await;
                apply_custom_font_name(&app_bg, clean);
            })
            .abort_handle();
        guard.font_debounce = Some(handle);
    }

    pub(crate) fn apply_wallpaper_search(&self, app: &App, action: WallpaperSearchAction) {
        self.wallpaper_search.apply(app, action);
    }

    pub(crate) fn update_actions(&self, f: impl FnOnce(&mut AppearanceActionsView)) {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        f(&mut guard.actions);
        if let Some(slices) = guard.slices.as_ref() {
            set_if_changed(&slices.actions, guard.actions.clone());
        }
    }

    fn publish_themes(&self, app: &App) {
        let version = app.state::<ThemesHandle>().app_version();
        let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(slices) = guard.slices.as_ref() {
            let open_id = guard.open_theme_id.clone();
            set_if_changed(
                &slices.themes,
                build_themes_view(app.store(), version, open_id),
            );
        }
    }

    fn publish_layouts(&self, app: &App) {
        let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(slices) = guard.slices.as_ref() {
            set_if_changed(&slices.layouts, build_layouts_view(app.store()));
        }
    }

    fn publish_layout_menu(&self, app: &App) {
        let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(slices) = guard.slices.as_ref() {
            let next = build_layout_menu_view(app.store(), guard.open_menu_scope);
            set_if_changed(&slices.layout_menu, next);
        }
    }
}

fn apply_custom_font_name(app: &App, clean: String) {
    let settings = app.state::<DesktopSettingsHandle>();
    settings.update(|s| {
        if s.custom_font_file.is_empty() && s.custom_font_name != clean {
            s.custom_font_name = clean;
        }
    });
}

pub(crate) fn register(app: &mut Builder) -> AppearanceSlices {
    let caps = *app
        .state::<Capabilities>()
        .unwrap_or(&Capabilities::desktop());
    let _meta = app.slice(UI_APPEARANCE_META_KEY, build_meta());
    let slices = AppearanceSlices {
        themes: app.slice(UI_APPEARANCE_THEMES_KEY, AppearanceThemesView::default()),
        layouts: app.slice(UI_LAYOUTS_KEY, build_layouts_view(app.store())),
        layout_menu: app.slice(UI_LAYOUT_MENU_KEY, LayoutMenuView::default()),
        actions: app.slice(UI_APPEARANCE_ACTIONS_KEY, AppearanceActionsView::default()),
        wallpaper_search: caps.wallpaper.then(|| {
            app.slice(
                UI_APPEARANCE_WALLPAPER_SEARCH_KEY,
                AppearanceWallpaperSearchView::default(),
            )
        }),
    };
    app.provide(AppearanceController::default());
    actions::register_methods(app);
    slices
}

pub(crate) fn bind(app: &App, slices: AppearanceSlices) -> AbortHandle {
    let caps = *app.state::<Capabilities>();
    let app_bg = app.clone();
    let controller = app.state::<AppearanceController>().clone();
    let has_wallpaper_search = slices.wallpaper_search.is_some();
    controller.attach(slices);
    controller.publish_themes(&app_bg);
    if caps.desktop_layout {
        controller.publish_layouts(&app_bg);
        controller.publish_layout_menu(&app_bg);
    }
    if has_wallpaper_search {
        controller.wallpaper_search.publish(&app_bg);
    }
    let drawing = app.watch_drawing();

    app.runtime()
        .spawn(async move {
            let store = app_bg.store().clone();
            run_projection(store, drawing, move |batch| {
                let (themes_hit, layouts_hit, wp_search_hit) = match &batch {
                    Batch::All => (true, caps.desktop_layout, caps.wallpaper),
                    Batch::Keys(keys) => (
                        keys.iter().any(|k| is_theme_key(k)),
                        caps.desktop_layout && keys.iter().any(|k| is_layout_key(k)),
                        caps.wallpaper && keys.iter().any(|k| is_wallpaper_search_key(k)),
                    ),
                };
                if themes_hit {
                    controller.publish_themes(&app_bg);
                }
                if layouts_hit {
                    controller.publish_layouts(&app_bg);
                    controller.publish_layout_menu(&app_bg);
                }
                if wp_search_hit {
                    controller.wallpaper_search.on_store_change(&app_bg);
                }
            })
            .await;
        })
        .abort_handle()
}
