use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::catalog::{Catalog, CatalogTheme, RevokedTheme, ThemeAuthor, ThemeFile, ThemePreview};
use crate::mini_player::limits::{
    MINI_PLAYER_FILE_NAME, MINI_PLAYER_MAX_BYTES, MINI_PREVIEW_GAME_NAME, MINI_PREVIEW_MAX_BYTES,
    MINI_PREVIEW_MAX_SIDE, MINI_PREVIEW_MIN_SIDE, MINI_PREVIEW_NORMAL_NAME,
};
use crate::rules::{
    ASSET_MAX_BYTES, ASSETS_MAX_COUNT, ASSETS_TOTAL_MAX_BYTES, AUTHOR_NAME_MAX_CHARS,
    CSS_MAX_BYTES, DESCRIPTION_MAX_CHARS, NAME_MAX_CHARS, PREVIEW_MAX_BYTES, PREVIEW_MAX_WIDTH,
    THEME_FONTS, THEME_LANGS, THEME_LICENSES, THEME_PREVIEW_PATHS, THEME_SCHEMES, ThemeScheme,
    compare_versions, is_clean_text, is_git_rev, is_github_login, is_hex_color, is_semver,
    is_sha256, is_theme_id, is_theme_path,
};

pub fn parse_index(json: &Value, app_version: &str) -> Option<Catalog> {
    let obj = json.as_object()?;
    if obj.get("schema").and_then(Value::as_u64) != Some(1) {
        return None;
    }
    let rev = obj.get("rev").and_then(Value::as_str)?;
    if !is_git_rev(rev) {
        return None;
    }
    let generated = obj.get("generated").and_then(Value::as_str)?;
    let raw_themes = obj.get("themes").and_then(Value::as_array)?;
    let revoked = parse_revoked(obj.get("revoked"));
    let mut themes: Vec<CatalogTheme> = Vec::new();
    for raw in raw_themes {
        let Some(theme) = parse_entry(raw, app_version) else {
            continue;
        };
        if themes.iter().any(|known| known.id == theme.id) {
            continue;
        }
        if revoked
            .iter()
            .any(|item| item.id == theme.id && item.hash == theme.hash)
        {
            continue;
        }
        themes.push(theme);
    }
    Some(Catalog {
        generated: generated.to_owned(),
        rev: rev.to_owned(),
        themes,
        revoked,
    })
}

fn parse_revoked(raw: Option<&Value>) -> Vec<RevokedTheme> {
    let Some(items) = raw.and_then(Value::as_array) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let obj = item.as_object()?;
            let id = obj.get("id").and_then(Value::as_str)?;
            let hash = obj.get("hash").and_then(Value::as_str)?;
            (is_theme_id(id) && is_sha256(hash)).then(|| RevokedTheme {
                id: id.to_owned(),
                hash: hash.to_owned(),
            })
        })
        .collect()
}

fn parse_entry(raw: &Value, app_version: &str) -> Option<CatalogTheme> {
    let obj = raw.as_object()?;
    let id = str_field(obj, "id")?;
    let rev = str_field(obj, "rev")?;
    let name = str_field(obj, "name")?;
    let version = str_field(obj, "version")?;
    let license = str_field(obj, "license")?;
    let hash = str_field(obj, "hash")?;
    let updated = str_field(obj, "updated")?;
    if !is_theme_id(id)
        || !is_git_rev(rev)
        || !is_semver(version)
        || !is_clean_text(name, NAME_MAX_CHARS)
        || !THEME_LICENSES.contains(&license)
        || !is_sha256(hash)
    {
        return None;
    }

    let min_app = optional_str(obj, "minApp", is_semver)?;
    let accent = optional_str(obj, "accent", is_hex_color)?;
    let background = optional_str(obj, "background", is_hex_color)?;
    let font = optional_str(obj, "font", |value| THEME_FONTS.contains(&value))?;
    let scheme = optional_str(obj, "scheme", |value| THEME_SCHEMES.contains(&value))?
        .and_then(|s| ThemeScheme::parse(&s));

    let description = parse_description(obj.get("description")?)?;
    let author = parse_author(obj.get("author")?)?;
    let preview = parse_preview(obj.get("preview")?)?;
    let mini_preview = parse_optional_mini_preview(obj, "miniPreview", MINI_PREVIEW_NORMAL_NAME)?;
    let mini_preview_game =
        parse_optional_mini_preview(obj, "miniPreviewGame", MINI_PREVIEW_GAME_NAME)?;
    let css = parse_file(obj.get("css")?, CSS_MAX_BYTES, |path| path == "theme.css")?;
    let mini_player = match obj.get("miniPlayer") {
        None | Some(Value::Null) => None,
        Some(raw) => Some(parse_file(raw, MINI_PLAYER_MAX_BYTES, |path| {
            path == MINI_PLAYER_FILE_NAME
        })?),
    };
    let assets = parse_assets(obj.get("assets")?)?;

    let size: u64 = u64::from(css.size) + assets.iter().map(|a| u64::from(a.size)).sum::<u64>();
    if obj.get("size").and_then(Value::as_u64) != Some(size) {
        return None;
    }

    let compatible = match &min_app {
        None => true,
        Some(min) => is_semver(app_version) && compare_versions(app_version, min) != Ordering::Less,
    };

    Some(CatalogTheme {
        id: id.to_owned(),
        rev: rev.to_owned(),
        name: name.to_owned(),
        description,
        version: version.to_owned(),
        author,
        license: license.to_owned(),
        min_app,
        accent,
        background,
        font,
        scheme,
        updated: updated.to_owned(),
        hash: hash.to_owned(),
        size: size as u32,
        preview,
        mini_preview,
        mini_preview_game,
        css,
        mini_player,
        assets,
        compatible,
    })
}

fn parse_file(raw: &Value, max: usize, path_ok: impl Fn(&str) -> bool) -> Option<ThemeFile> {
    let obj = raw.as_object()?;
    let path = str_field(obj, "path")?;
    let sha256 = str_field(obj, "sha256")?;
    let size = size_field(obj, "size", max)?;
    if !path_ok(path) || !is_sha256(sha256) {
        return None;
    }
    Some(ThemeFile {
        path: path.to_owned(),
        sha256: sha256.to_owned(),
        size,
    })
}

fn parse_preview(raw: &Value) -> Option<ThemePreview> {
    let file = parse_file(raw, PREVIEW_MAX_BYTES, |path| {
        THEME_PREVIEW_PATHS.contains(&path)
    })?;
    let obj = raw.as_object()?;
    let width = size_field(obj, "width", PREVIEW_MAX_WIDTH as usize)?;
    let height = size_field(obj, "height", PREVIEW_MAX_WIDTH as usize)?;
    if width == 0 || height == 0 {
        return None;
    }
    Some(ThemePreview {
        path: file.path,
        sha256: file.sha256,
        size: file.size,
        width,
        height,
    })
}

fn parse_optional_mini_preview(
    obj: &Map<String, Value>,
    key: &str,
    expected_path: &str,
) -> Option<Option<ThemePreview>> {
    match obj.get(key) {
        None | Some(Value::Null) => Some(None),
        Some(raw) => {
            let file = parse_file(raw, MINI_PREVIEW_MAX_BYTES, |path| path == expected_path)?;
            let map = raw.as_object()?;
            let width = size_field(map, "width", MINI_PREVIEW_MAX_SIDE as usize)?;
            let height = size_field(map, "height", MINI_PREVIEW_MAX_SIDE as usize)?;
            if width < MINI_PREVIEW_MIN_SIDE || height < MINI_PREVIEW_MIN_SIDE {
                return None;
            }
            Some(Some(ThemePreview {
                path: file.path,
                sha256: file.sha256,
                size: file.size,
                width,
                height,
            }))
        }
    }
}

fn parse_assets(raw: &Value) -> Option<Vec<ThemeFile>> {
    let items = raw.as_array()?;
    if items.len() > ASSETS_MAX_COUNT {
        return None;
    }
    let mut assets: Vec<ThemeFile> = Vec::with_capacity(items.len());
    for item in items {
        let file = parse_file(item, ASSET_MAX_BYTES, |path| {
            path.starts_with("assets/") && is_theme_path(path)
        })?;
        if assets.iter().any(|existing| existing.path == file.path) {
            return None;
        }
        assets.push(file);
    }
    let total: usize = assets.iter().map(|a| a.size as usize).sum();
    (total <= ASSETS_TOTAL_MAX_BYTES).then_some(assets)
}

fn parse_description(raw: &Value) -> Option<BTreeMap<String, String>> {
    let obj = raw.as_object()?;
    if obj.is_empty() || obj.len() > THEME_LANGS.len() {
        return None;
    }
    let mut out = BTreeMap::new();
    for (lang, value) in obj {
        let text = value.as_str()?;
        if !THEME_LANGS.contains(&lang.as_str()) || !is_clean_text(text, DESCRIPTION_MAX_CHARS) {
            return None;
        }
        out.insert(lang.clone(), text.to_owned());
    }
    Some(out)
}

fn parse_author(raw: &Value) -> Option<ThemeAuthor> {
    let obj = raw.as_object()?;
    let name = str_field(obj, "name")?;
    if !is_clean_text(name, AUTHOR_NAME_MAX_CHARS) {
        return None;
    }
    let github = optional_str(obj, "github", is_github_login)?;
    Some(ThemeAuthor {
        name: name.to_owned(),
        github,
    })
}

fn str_field<'a>(obj: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    obj.get(key)?.as_str()
}

fn size_field(obj: &Map<String, Value>, key: &str, max: usize) -> Option<u32> {
    let value = obj.get(key)?.as_u64()?;
    (value <= max as u64).then_some(value as u32)
}

fn optional_str(
    obj: &Map<String, Value>,
    key: &str,
    check: impl Fn(&str) -> bool,
) -> Option<Option<String>> {
    match obj.get(key) {
        None | Some(Value::Null) => Some(None),
        Some(value) => {
            let text = value.as_str()?;
            check(text).then(|| Some(text.to_owned()))
        }
    }
}
