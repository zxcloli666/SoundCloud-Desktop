use std::collections::HashSet;

use sc_app::Store;
use sc_settings::Language;
use scd_themes::catalog::{Catalog, pick_description};
use scd_themes::fonts::{font_stack, interface_font_from_theme};
use scd_themes::records::{has_update, is_broken, rollback_target};
use scd_themes::slices::{
    ACTIVE_KEY, ActiveThemeSlice, CATALOG_KEY, CatalogSlice, ERROR_KEY, INSTALLED_KEY,
    InstalledSlice, TRIAL_KEY, ThemeErrorSlice, TrialSlice,
};
use scd_themes::{MINI_PLAYER_KEY, mini_preview_game_url, mini_preview_url, preview_url};
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::types::{AppearanceThemesView, ThemeCatalogItemView};

const THEMES_GUIDE_BASE: &str = "https://github.com/zxcloli666/SoundCloud-Desktop/blob/main/themes";

fn read_slice<T: DeserializeOwned + Default>(store: &Store, key: &str) -> T {
    store
        .get(key)
        .and_then(|s| serde_json::from_value((*s.value).clone()).ok())
        .unwrap_or_default()
}

fn read_lang(store: &Store) -> &'static str {
    let lang = store
        .get(sc_settings::SLICE_KEY)
        .and_then(|s| s.value.get("language").cloned())
        .and_then(|v| serde_json::from_value::<Language>(v).ok())
        .unwrap_or_default();
    match lang {
        Language::En => "en",
        Language::Ru => "ru",
        Language::Tr => "tr",
        Language::Ko => "ko",
        Language::Pt => "pt",
        Language::Es => "es",
        Language::Fr => "fr",
        Language::Uk => "uk",
        Language::De => "de",
        Language::Ar => "ar",
        Language::Zh => "zh",
    }
}

fn theme_font_family(font: Option<&str>) -> Option<String> {
    let raw = font?;
    let parsed = interface_font_from_theme(raw)?;
    Some(font_stack(parsed, ""))
}

fn catalog_for_records(cat: &CatalogSlice) -> Option<Catalog> {
    if cat.themes.is_empty() && cat.revoked.is_empty() {
        return None;
    }
    Some(Catalog {
        generated: cat.generated.clone().unwrap_or_default(),
        rev: cat.rev.clone().unwrap_or_default(),
        themes: cat.themes.clone(),
        revoked: cat.revoked.clone(),
    })
}

pub(crate) fn build_themes_view(
    store: &Store,
    app_version: &str,
    open_id: Option<String>,
) -> AppearanceThemesView {
    let catalog: CatalogSlice = read_slice(store, CATALOG_KEY);
    let installed: InstalledSlice = read_slice(store, INSTALLED_KEY);
    let active: Option<ActiveThemeSlice> = store
        .get(ACTIVE_KEY)
        .and_then(|s| serde_json::from_value((*s.value).clone()).ok());
    let trial: TrialSlice = read_slice(store, TRIAL_KEY);
    let error: ThemeErrorSlice = read_slice(store, ERROR_KEY);
    let lang = read_lang(store);
    let cat_model = catalog_for_records(&catalog);

    let active_id = if installed.enabled {
        installed.active_id.clone()
    } else {
        None
    };
    let trying_id = trial.active.as_ref().map(|t| t.id.as_str());
    let mut seen = HashSet::new();
    let mut rows: Vec<(String, ThemeCatalogItemView)> =
        Vec::with_capacity(catalog.themes.len() + installed.items.len());

    for entry in &catalog.themes {
        seen.insert(entry.id.clone());
        let inst = installed.items.get(&entry.id);
        let is_active = active_id.as_deref() == Some(entry.id.as_str());
        let is_trying = trying_id == Some(entry.id.as_str());
        let update_ready = inst.is_some_and(|i| has_update(i, entry, app_version));
        let rollback = inst
            .and_then(|i| rollback_target(i, cat_model.as_ref(), &entry.id, app_version))
            .map(|prev| prev.version.clone());
        let broken = inst.is_some_and(|i| is_broken(i, &i.current.hash, app_version));
        let can_apply = inst.map_or(entry.compatible, |_| !broken);
        let locked = match inst {
            Some(_) => !can_apply && !update_ready && !is_active,
            None => !entry.compatible,
        };
        let font = entry
            .font
            .clone()
            .or_else(|| inst.and_then(|i| i.current.font.clone()));
        let font_family = theme_font_family(font.as_deref());
        rows.push((
            entry.updated.clone(),
            ThemeCatalogItemView {
                id: entry.id.clone(),
                name: entry.name.clone(),
                description: pick_description(&entry.description, lang).to_owned(),
                author_name: Some(entry.author.name.clone()),
                author_github: entry.author.github.clone(),
                version: entry.version.clone(),
                installed_version: inst.map(|i| i.current.version.clone()),
                previous_version: rollback.clone(),
                min_app: entry.min_app.clone(),
                compatible: entry.compatible,
                size: entry.size,
                accent: entry
                    .accent
                    .clone()
                    .or_else(|| inst.and_then(|i| i.current.accent.clone())),
                background: entry
                    .background
                    .clone()
                    .or_else(|| inst.and_then(|i| i.current.background.clone())),
                font,
                font_family,
                scheme: entry.scheme.or_else(|| inst.and_then(|i| i.current.scheme)),
                preview_url: Some(preview_url(&entry.id, &entry.preview.sha256)),
                mini_preview_url: entry
                    .mini_preview
                    .as_ref()
                    .map(|p| mini_preview_url(&entry.id, &p.sha256)),
                mini_preview_game_url: entry
                    .mini_preview_game
                    .as_ref()
                    .map(|p| mini_preview_game_url(&entry.id, &p.sha256)),
                has_mini_player: entry.mini_player.is_some()
                    || inst.is_some_and(|i| i.current.files.mini_player.is_some()),
                installed: inst.is_some(),
                active: is_active,
                trying: is_trying,
                pinned: inst.is_some_and(|i| i.pinned),
                has_update: update_ready,
                can_rollback: rollback.is_some(),
                is_broken: broken,
                can_apply,
                locked,
                in_catalog: true,
            },
        ));
    }

    for (id, inst) in &installed.items {
        if !seen.insert(id.clone()) {
            continue;
        }
        let is_active = active_id.as_deref() == Some(id.as_str());
        let is_trying = trying_id == Some(id.as_str());
        let rollback = rollback_target(inst, cat_model.as_ref(), id, app_version)
            .map(|prev| prev.version.clone());
        let broken = is_broken(inst, &inst.current.hash, app_version);
        let can_apply = !broken;
        let font_family = theme_font_family(inst.current.font.as_deref());
        rows.push((
            String::new(),
            ThemeCatalogItemView {
                id: id.clone(),
                name: inst.current.name.clone(),
                description: String::new(),
                author_name: None,
                author_github: None,
                version: inst.current.version.clone(),
                installed_version: Some(inst.current.version.clone()),
                previous_version: rollback.clone(),
                min_app: None,
                compatible: true,
                size: 0,
                accent: inst.current.accent.clone(),
                background: inst.current.background.clone(),
                font: inst.current.font.clone(),
                font_family,
                scheme: inst.current.scheme,
                preview_url: None,
                mini_preview_url: None,
                mini_preview_game_url: None,
                has_mini_player: inst.current.files.mini_player.is_some(),
                installed: true,
                active: is_active,
                trying: is_trying,
                pinned: inst.pinned,
                has_update: false,
                can_rollback: rollback.is_some(),
                is_broken: broken,
                can_apply,
                locked: !can_apply && !is_active,
                in_catalog: false,
            },
        ));
    }

    rows.sort_by(|(au, a), (bu, b)| {
        b.active
            .cmp(&a.active)
            .then_with(|| b.installed.cmp(&a.installed))
            .then_with(|| bu.cmp(au))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    let items: Vec<ThemeCatalogItemView> = rows.into_iter().map(|(_, item)| item).collect();

    let valid_open = open_id.filter(|id| items.iter().any(|item| &item.id == id));
    let plain = active.as_ref().is_none_or(|a| a.id.is_none());
    let guide_url = format!(
        "{THEMES_GUIDE_BASE}/{}",
        if lang == "ru" {
            "README.ru.md"
        } else {
            "README.md"
        }
    );
    AppearanceThemesView {
        status: catalog.status,
        enabled: installed.enabled,
        auto_update: installed.auto_update,
        active_id,
        plain,
        busy: catalog.busy,
        open_id: valid_open,
        guide_url,
        error: error.last,
        trial: trial.active,
        items,
    }
}

pub(crate) fn is_theme_key(key: &str) -> bool {
    matches!(
        key,
        CATALOG_KEY
            | INSTALLED_KEY
            | ACTIVE_KEY
            | MINI_PLAYER_KEY
            | TRIAL_KEY
            | ERROR_KEY
            | sc_settings::SLICE_KEY
    )
}

pub(crate) fn read_chat_nav_visible(store: &Store) -> bool {
    store
        .get(crate::ui_chat::UI_CHAT_SHELL_KEY)
        .and_then(|s| s.value.get("nav_visible").and_then(Value::as_bool))
        .unwrap_or(true)
}
