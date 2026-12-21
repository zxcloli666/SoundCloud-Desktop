use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::rules::{AssetType, sniff_asset_type};

pub const CSS_ASSETS_ROUTE: &str = "css_assets";
pub const CSS_ASSETS_URL_PREFIX: &str = "/m/css_assets/";
pub const CSS_ASSET_PREFIX: &str = "sc-assets/";
pub const CSS_ASSET_MAX_BYTES: usize = 10 * 1024 * 1024;
pub const CSS_ASSET_EXTENSIONS: [&str; 7] = ["png", "jpg", "jpeg", "webp", "gif", "svg", "avif"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct CssAssetItem {
    pub name: String,
    pub url: String,
    pub snippet: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CssAssetError {
    Type,
    Size,
    Failed,
}

pub fn assets_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("css-assets")
}

pub fn snippet_for(name: &str) -> String {
    format!("url(\"{CSS_ASSET_PREFIX}{name}\")")
}

pub fn url_for(name: &str) -> String {
    format!("{CSS_ASSETS_URL_PREFIX}{name}")
}

pub fn is_safe_asset_file(name: &str) -> bool {
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") {
        return false;
    }
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    !stem.is_empty() && CSS_ASSET_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str())
}

pub fn safe_asset_name(file_name: &str) -> Option<(String, String)> {
    let dot = file_name.rfind('.')?;
    if dot == 0 {
        return None;
    }
    let ext = file_name[dot + 1..].to_ascii_lowercase();
    if !CSS_ASSET_EXTENSIONS.contains(&ext.as_str()) {
        return None;
    }
    let raw_base = file_name[..dot].to_ascii_lowercase();
    let mut collapsed = String::new();
    let mut prev_dash = false;
    for ch in raw_base.chars() {
        let ok = ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-';
        if ok {
            collapsed.push(ch);
            prev_dash = false;
        } else if !prev_dash {
            collapsed.push('-');
            prev_dash = true;
        }
    }
    let trimmed = collapsed.trim_matches('-');
    let truncated: String = trimmed.chars().take(48).collect();
    let base = if truncated.is_empty() {
        "image".to_owned()
    } else {
        truncated
    };
    Some((base, ext))
}

pub fn list_assets(dir: &Path) -> Vec<CssAssetItem> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| is_safe_asset_file(name))
        .collect();
    names.sort();
    names
        .into_iter()
        .map(|name| CssAssetItem {
            url: url_for(&name),
            snippet: snippet_for(&name),
            name,
        })
        .collect()
}

pub fn add_asset_from_path(dir: &Path, source_path: &Path) -> Result<CssAssetItem, CssAssetError> {
    let file_name = source_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or(CssAssetError::Type)?;
    let (base, ext) = safe_asset_name(file_name).ok_or(CssAssetError::Type)?;
    let meta = std::fs::metadata(source_path).map_err(|_| CssAssetError::Failed)?;
    if meta.len() as usize > CSS_ASSET_MAX_BYTES {
        return Err(CssAssetError::Size);
    }
    let bytes = std::fs::read(source_path).map_err(|_| CssAssetError::Failed)?;
    if bytes.len() > CSS_ASSET_MAX_BYTES {
        return Err(CssAssetError::Size);
    }
    let expected = AssetType::from_ext(&ext).ok_or(CssAssetError::Type)?;
    let actual = sniff_asset_type(&bytes).ok_or(CssAssetError::Type)?;
    if actual != expected {
        return Err(CssAssetError::Type);
    }
    std::fs::create_dir_all(dir).map_err(|_| CssAssetError::Failed)?;
    let mut name = format!("{base}.{ext}");
    let mut n = 2u32;
    while dir.join(&name).exists() {
        name = format!("{base}-{n}.{ext}");
        n += 1;
    }
    let target = dir.join(&name);
    let tmp = dir.join(format!("{name}.tmp"));
    std::fs::write(&tmp, &bytes).map_err(|_| CssAssetError::Failed)?;
    if std::fs::rename(&tmp, &target).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return Err(CssAssetError::Failed);
    }
    Ok(CssAssetItem {
        url: url_for(&name),
        snippet: snippet_for(&name),
        name,
    })
}

pub fn remove_asset(dir: &Path, name: &str) -> Result<(), CssAssetError> {
    if !is_safe_asset_file(name) {
        return Err(CssAssetError::Failed);
    }
    match std::fs::remove_file(dir.join(name)) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(CssAssetError::Failed),
    }
}
