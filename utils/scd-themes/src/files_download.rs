use std::sync::PoisonError;

use crate::catalog::{CatalogTheme, ThemeFile, file_url, local_name};
use crate::css_guard::inspect_theme_css;
use crate::files::{FileStoreError, InstalledVersion, ThemeFileStore, ThemeFiles};
use crate::mini_player::limits::{MINI_PLAYER_FILE_NAME, MINI_PLAYER_MAX_BYTES};
use crate::rules::{ASSET_MAX_BYTES, AssetType, CSS_MAX_BYTES, sniff_asset_type};
use crate::seams::{FetchError, NetFetcher};
use crate::svg_guard::inspect_svg;

const CSS_PATH: &str = "theme.css";
const ASSET_PREFIX: &str = "assets/";

impl ThemeFileStore {
    pub async fn download_version(
        &self,
        fetcher: &NetFetcher,
        raw_base: &str,
        entry: &CatalogTheme,
    ) -> Result<InstalledVersion, FileStoreError> {
        let mut files =
            Vec::with_capacity(1 + usize::from(entry.mini_player.is_some()) + entry.assets.len());
        files.push(entry.css.clone());
        if let Some(mp) = &entry.mini_player {
            files.push(mp.clone());
        }
        files.extend(entry.assets.iter().cloned());
        self.store_files(fetcher, raw_base, &entry.id, &entry.rev, &files)
            .await?;
        let assets = entry
            .assets
            .iter()
            .map(|asset| {
                (
                    asset
                        .path
                        .strip_prefix(ASSET_PREFIX)
                        .unwrap_or(&asset.path)
                        .to_owned(),
                    local_name(asset),
                )
            })
            .collect();
        Ok(InstalledVersion {
            version: entry.version.clone(),
            hash: entry.hash.clone(),
            rev: entry.rev.clone(),
            name: entry.name.clone(),
            accent: entry.accent.clone(),
            background: entry.background.clone(),
            font: entry.font.clone(),
            scheme: entry.scheme,
            files: ThemeFiles {
                css: local_name(&entry.css),
                mini_player: entry.mini_player.as_ref().map(local_name),
                assets,
            },
        })
    }

    pub async fn repair(
        &self,
        fetcher: &NetFetcher,
        raw_base: &str,
        id: &str,
        installed: &InstalledVersion,
    ) -> Result<(), FileStoreError> {
        let mut files = vec![ThemeFile {
            path: CSS_PATH.to_owned(),
            sha256: installed.files.css.chars().take(64).collect(),
            size: CSS_MAX_BYTES as u32,
        }];
        if let Some(mp) = &installed.files.mini_player {
            files.push(ThemeFile {
                path: MINI_PLAYER_FILE_NAME.to_owned(),
                sha256: mp.chars().take(64).collect(),
                size: MINI_PLAYER_MAX_BYTES as u32,
            });
        }
        for (name, local) in &installed.files.assets {
            files.push(ThemeFile {
                path: format!("{ASSET_PREFIX}{name}"),
                sha256: local.chars().take(64).collect(),
                size: ASSET_MAX_BYTES as u32,
            });
        }
        self.store_files(fetcher, raw_base, id, &installed.rev, &files)
            .await
    }

    async fn store_files(
        &self,
        fetcher: &NetFetcher,
        raw_base: &str,
        id: &str,
        rev: &str,
        files: &[ThemeFile],
    ) -> Result<(), FileStoreError> {
        let names: Vec<String> = files.iter().map(local_name).collect();
        let asset_names: Vec<String> = files
            .iter()
            .filter_map(|f| f.path.strip_prefix(ASSET_PREFIX).map(str::to_owned))
            .collect();
        let asset_refs: Vec<&str> = asset_names.iter().map(String::as_str).collect();
        {
            let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
            for name in &names {
                *pending.entry(name.clone()).or_insert(0) += 1;
            }
        }
        let result = self
            .store_files_inner(fetcher, raw_base, id, rev, files, &asset_refs)
            .await;
        {
            let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
            for name in &names {
                if let Some(count) = pending.get_mut(name) {
                    if *count <= 1 {
                        pending.remove(name);
                    } else {
                        *count -= 1;
                    }
                }
            }
        }
        result
    }

    async fn store_files_inner(
        &self,
        fetcher: &NetFetcher,
        raw_base: &str,
        id: &str,
        rev: &str,
        files: &[ThemeFile],
        asset_names: &[&str],
    ) -> Result<(), FileStoreError> {
        for file in files {
            let name = local_name(file);
            if self.dir.join(&name).exists() {
                continue;
            }
            let url = file_url(raw_base, rev, id, &file.path);
            let bytes = fetcher
                .fetch(&url, file.size as usize, Some(&file.sha256))
                .await
                .map_err(|err| match err {
                    FetchError::HashMismatch => FileStoreError::Check(err.to_string()),
                    _ => FileStoreError::Download(err.to_string()),
                })?;
            let ext = name.split_once('.').map_or("", |(_, ext)| ext);
            if file.path == CSS_PATH {
                let text = std::str::from_utf8(&bytes)
                    .map_err(|_| FileStoreError::Check("not utf-8".to_owned()))?;
                let report = inspect_theme_css(text, asset_names);
                if let Some(first) = report.errors.first() {
                    return Err(FileStoreError::Check(first.message.clone()));
                }
            } else if file.path == MINI_PLAYER_FILE_NAME {
                if bytes.len() > MINI_PLAYER_MAX_BYTES {
                    return Err(FileStoreError::Check(
                        "mini-player.json too large".to_owned(),
                    ));
                }
                if std::str::from_utf8(&bytes).is_err() {
                    return Err(FileStoreError::Check(
                        "mini-player.json is not utf-8".to_owned(),
                    ));
                }
            } else {
                let expected = AssetType::from_ext(ext);
                let actual = sniff_asset_type(&bytes);
                if actual.is_none() || actual != expected {
                    return Err(FileStoreError::Check(format!("{}: wrong type", file.path)));
                }
                if actual == Some(AssetType::Svg) {
                    let text = std::str::from_utf8(&bytes)
                        .map_err(|_| FileStoreError::Check("not utf-8".to_owned()))?;
                    if !inspect_svg(text).errors.is_empty() {
                        return Err(FileStoreError::Check(format!("{}: unsafe svg", file.path)));
                    }
                }
            }
            self.store_checked(&file.sha256, ext, &bytes)?;
        }
        Ok(())
    }
}
