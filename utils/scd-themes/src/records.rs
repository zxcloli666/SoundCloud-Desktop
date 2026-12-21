use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::catalog::{Catalog, CatalogTheme};
use crate::files::InstalledVersion;
use crate::rules::compare_versions;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct InstalledTheme {
    #[serde(flatten)]
    pub current: InstalledVersion,
    pub pinned: bool,
    #[ts(type = "number")]
    #[serde(alias = "installedAt")]
    pub installed_at: u64,
    pub previous: Option<InstalledVersion>,
    #[serde(alias = "brokenFor")]
    pub broken_for: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", default)]
pub struct PersistedThemes {
    pub installed: BTreeMap<String, InstalledTheme>,
    #[serde(alias = "activeId")]
    pub active_id: Option<String>,
    pub enabled: bool,
    #[serde(alias = "autoUpdate")]
    pub auto_update: bool,
    #[serde(alias = "checkedAt")]
    pub checked_at: u64,
}

impl Default for PersistedThemes {
    fn default() -> Self {
        Self {
            installed: BTreeMap::new(),
            active_id: None,
            enabled: true,
            auto_update: true,
            checked_at: 0,
        }
    }
}

pub fn broken_key(hash: &str, app_version: &str) -> String {
    format!("{hash}@{app_version}")
}

pub fn is_broken(theme: &InstalledTheme, hash: &str, app_version: &str) -> bool {
    theme
        .broken_for
        .as_deref()
        .is_some_and(|key| key == broken_key(hash, app_version))
}

pub fn is_revoked(catalog: Option<&Catalog>, id: &str, hash: &str) -> bool {
    catalog.is_some_and(|cat| {
        cat.revoked
            .iter()
            .any(|item| item.id == id && item.hash == hash)
    })
}

pub fn rollback_target<'a>(
    theme: &'a InstalledTheme,
    catalog: Option<&Catalog>,
    id: &str,
    app_version: &str,
) -> Option<&'a InstalledVersion> {
    let previous = theme.previous.as_ref()?;
    if is_revoked(catalog, id, &previous.hash) || is_broken(theme, &previous.hash, app_version) {
        return None;
    }
    Some(previous)
}

pub fn has_update(theme: &InstalledTheme, entry: &CatalogTheme, app_version: &str) -> bool {
    entry.compatible
        && entry.hash != theme.current.hash
        && !is_broken(theme, &entry.hash, app_version)
        && compare_versions(&entry.version, &theme.current.version) == Ordering::Greater
}

pub fn active_theme<'a>(
    state: &'a PersistedThemes,
    app_version: &str,
) -> Option<(&'a str, &'a InstalledTheme)> {
    if !state.enabled {
        return None;
    }
    let id = state.active_id.as_deref()?;
    let theme = state.installed.get(id)?;
    (!is_broken(theme, &theme.current.hash, app_version)).then_some((id, theme))
}

pub fn with_version(
    version: InstalledVersion,
    current: Option<&InstalledTheme>,
    now_ms: u64,
) -> InstalledTheme {
    if let Some(existing) = current
        && existing.current.hash == version.hash
    {
        return InstalledTheme {
            current: version,
            pinned: existing.pinned,
            installed_at: existing.installed_at,
            previous: existing.previous.clone(),
            broken_for: existing.broken_for.clone(),
        };
    }
    InstalledTheme {
        current: version,
        pinned: current.is_some_and(|c| c.pinned),
        installed_at: now_ms,
        previous: current.map(|c| c.current.clone()),
        broken_for: current.and_then(|c| c.broken_for.clone()),
    }
}

pub fn rolled_back(
    theme: &InstalledTheme,
    previous: &InstalledVersion,
    pinned: bool,
) -> InstalledTheme {
    InstalledTheme {
        current: previous.clone(),
        pinned,
        installed_at: theme.installed_at,
        previous: Some(theme.current.clone()),
        broken_for: theme.broken_for.clone(),
    }
}
