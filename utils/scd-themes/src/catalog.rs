use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

pub use crate::catalog_parse::parse_index;
use crate::rules::{INDEX_MAX_BYTES, ThemeScheme};
use crate::seams::{FetchError, NetFetcher};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ThemeFile {
    pub path: String,
    pub sha256: String,
    pub size: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ThemePreview {
    pub path: String,
    pub sha256: String,
    pub size: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ThemeAuthor {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub github: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct CatalogTheme {
    pub id: String,
    pub rev: String,
    pub name: String,
    pub description: BTreeMap<String, String>,
    pub version: String,
    pub author: ThemeAuthor,
    pub license: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(alias = "minApp")]
    pub min_app: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheme: Option<ThemeScheme>,
    pub updated: String,
    pub hash: String,
    pub size: u32,
    pub preview: ThemePreview,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(alias = "miniPreview")]
    pub mini_preview: Option<ThemePreview>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(alias = "miniPreviewGame")]
    pub mini_preview_game: Option<ThemePreview>,
    pub css: ThemeFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(alias = "miniPlayer")]
    pub mini_player: Option<ThemeFile>,
    pub assets: Vec<ThemeFile>,
    pub compatible: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct RevokedTheme {
    pub id: String,
    pub hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct Catalog {
    pub generated: String,
    pub rev: String,
    pub themes: Vec<CatalogTheme>,
    pub revoked: Vec<RevokedTheme>,
}

pub fn index_url(base: &str) -> String {
    format!("{base}/refs/heads/themes-dist/v1/index.json")
}

pub fn file_url(base: &str, rev: &str, id: &str, path: &str) -> String {
    format!("{base}/{rev}/themes/{id}/{path}")
}

pub fn local_name(file: &ThemeFile) -> String {
    let ext = file
        .path
        .rsplit_once('.')
        .map_or("", |(_, ext)| ext)
        .to_ascii_lowercase();
    format!("{}.{ext}", file.sha256)
}

pub fn pick_description<'a>(description: &'a BTreeMap<String, String>, lang: &str) -> &'a str {
    let short = lang
        .chars()
        .take(2)
        .collect::<String>()
        .to_ascii_lowercase();
    description
        .get(&short)
        .or_else(|| description.get("en"))
        .or_else(|| description.get("ru"))
        .or_else(|| description.values().next())
        .map(String::as_str)
        .unwrap_or("")
}

pub fn cache_path(data_dir: &Path) -> PathBuf {
    data_dir.join("themes").join("index.json")
}

pub fn read_cached_catalog(data_dir: &Path, app_version: &str) -> Option<Catalog> {
    let bytes = std::fs::read(cache_path(data_dir)).ok()?;
    let json: Value = serde_json::from_slice(&bytes).ok()?;
    parse_index(&json, app_version)
}

pub async fn load_catalog(
    fetcher: &NetFetcher,
    raw_base: &str,
    data_dir: &Path,
    app_version: &str,
) -> Result<Catalog, String> {
    let url = index_url(raw_base);
    let bytes = fetcher
        .fetch(&url, INDEX_MAX_BYTES, None)
        .await
        .map_err(|err: FetchError| err.to_string())?;
    let json: Value = serde_json::from_slice(&bytes).map_err(|err| err.to_string())?;
    let catalog =
        parse_index(&json, app_version).ok_or_else(|| "themes index rejected".to_owned())?;
    let path = cache_path(data_dir);
    let _ = tokio::task::spawn_blocking(move || {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, &bytes).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    })
    .await;
    Ok(catalog)
}
