use std::collections::BTreeMap;
use std::path::Path;

use sc_store::legacy::parse_zustand;
use serde::Deserialize;

use crate::files::{InstalledVersion, ThemeFiles, is_file_name};
use crate::records::{InstalledTheme, PersistedThemes};
use crate::rules::{
    THEME_FONTS, ThemeScheme, is_git_rev, is_hex_color, is_semver, is_sha256, is_theme_asset_name,
    is_theme_id,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyState {
    #[serde(default)]
    installed: BTreeMap<String, LegacyInstalledTheme>,
    #[serde(default)]
    active_id: Option<String>,
    #[serde(default = "default_true")]
    enabled: bool,
    #[serde(default = "default_true")]
    auto_update: bool,
    #[serde(default)]
    checked_at: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyInstalledTheme {
    version: String,
    hash: String,
    rev: String,
    name: String,
    #[serde(default)]
    accent: Option<String>,
    #[serde(default)]
    background: Option<String>,
    #[serde(default)]
    font: Option<String>,
    #[serde(default)]
    scheme: Option<String>,
    files: LegacyThemeFiles,
    #[serde(default)]
    pinned: bool,
    #[serde(default)]
    installed_at: u64,
    #[serde(default)]
    previous: Option<LegacyInstalledVersion>,
    #[serde(default)]
    broken_for: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyInstalledVersion {
    version: String,
    hash: String,
    rev: String,
    name: String,
    #[serde(default)]
    accent: Option<String>,
    #[serde(default)]
    background: Option<String>,
    #[serde(default)]
    font: Option<String>,
    #[serde(default)]
    scheme: Option<String>,
    files: LegacyThemeFiles,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyThemeFiles {
    css: String,
    #[serde(default)]
    assets: BTreeMap<String, String>,
}

fn default_true() -> bool {
    true
}

pub fn import_v1(path: &Path) -> Option<PersistedThemes> {
    let bytes = std::fs::read(path).ok()?;
    import_v1_bytes(&bytes)
}

pub fn import_v1_bytes(bytes: &[u8]) -> Option<PersistedThemes> {
    let doc = parse_zustand(bytes).ok()?;
    if doc.version > 1 {
        tracing::warn!(
            version = doc.version,
            "unsupported legacy sc-themes version"
        );
        return None;
    }
    let raw: LegacyState = serde_json::from_value(doc.state).ok()?;
    let mut installed = BTreeMap::new();
    for (id, entry) in raw.installed {
        if !is_theme_id(&id) {
            continue;
        }
        let Some(current) = convert_version(
            entry.version,
            entry.hash,
            entry.rev,
            entry.name,
            entry.accent,
            entry.background,
            entry.font,
            entry.scheme,
            entry.files,
        ) else {
            continue;
        };
        let previous = entry.previous.and_then(|prev| {
            convert_version(
                prev.version,
                prev.hash,
                prev.rev,
                prev.name,
                prev.accent,
                prev.background,
                prev.font,
                prev.scheme,
                prev.files,
            )
        });
        installed.insert(
            id,
            InstalledTheme {
                current,
                pinned: entry.pinned,
                installed_at: entry.installed_at,
                previous,
                broken_for: entry.broken_for,
            },
        );
    }
    let active_id = raw
        .active_id
        .filter(|id| installed.contains_key(id.as_str()));
    Some(PersistedThemes {
        installed,
        active_id,
        enabled: raw.enabled,
        auto_update: raw.auto_update,
        checked_at: raw.checked_at,
    })
}

#[allow(clippy::too_many_arguments)]
fn convert_version(
    version: String,
    hash: String,
    rev: String,
    name: String,
    accent: Option<String>,
    background: Option<String>,
    font: Option<String>,
    scheme: Option<String>,
    files: LegacyThemeFiles,
) -> Option<InstalledVersion> {
    if !is_semver(&version) || !is_sha256(&hash) || !is_git_rev(&rev) || name.trim().is_empty() {
        return None;
    }
    if !is_file_name(&files.css) || !files.css.ends_with(".css") {
        return None;
    }
    let mut clean_assets = BTreeMap::new();
    for (key, local) in files.assets {
        if !is_theme_asset_name(&key) || !is_file_name(&local) || local.ends_with(".css") {
            return None;
        }
        clean_assets.insert(key, local);
    }
    Some(InstalledVersion {
        version,
        hash,
        rev,
        name: name.trim().to_owned(),
        accent: accent.filter(|c| is_hex_color(c)),
        background: background.filter(|c| is_hex_color(c)),
        font: font.filter(|f| THEME_FONTS.contains(&f.as_str())),
        scheme: scheme.as_deref().and_then(ThemeScheme::parse),
        files: ThemeFiles {
            css: files.css,
            mini_player: None,
            assets: clean_assets,
        },
    })
}
