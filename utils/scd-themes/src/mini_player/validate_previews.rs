use std::path::Path;

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::catalog::{ThemeFile, ThemePreview};
use crate::mini_player::limits::{
    MINI_PLAYER_FILE_NAME, MINI_PREVIEW_GAME_NAME, MINI_PREVIEW_MAX_BYTES, MINI_PREVIEW_MAX_SIDE,
    MINI_PREVIEW_MIN_SIDE, MINI_PREVIEW_NORMAL_NAME,
};
use crate::mini_player::validate_mini_player_bytes;
use crate::rules::{AssetType, image_size, sniff_asset_type};

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct MiniPlayerBundleReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mini_player: Option<ThemeFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mini_preview: Option<ThemePreview>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mini_preview_game: Option<ThemePreview>,
    pub assets: Vec<String>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn validate_mini_preview_bytes(file_name: &str, bytes: &[u8]) -> Result<ThemePreview, String> {
    if sniff_asset_type(bytes) != Some(AssetType::Png) {
        return Err(format!("{file_name}: content is not png"));
    }
    if bytes.len() > MINI_PREVIEW_MAX_BYTES {
        return Err(format!(
            "{file_name}: bigger than {MINI_PREVIEW_MAX_BYTES} bytes"
        ));
    }
    let Some(size) = image_size(bytes) else {
        return Err(format!("{file_name}: cannot read the image size"));
    };
    if size.width < MINI_PREVIEW_MIN_SIDE
        || size.height < MINI_PREVIEW_MIN_SIDE
        || size.width > MINI_PREVIEW_MAX_SIDE
        || size.height > MINI_PREVIEW_MAX_SIDE
    {
        return Err(format!(
            "{file_name}: {}x{} is outside {MINI_PREVIEW_MIN_SIDE}-{MINI_PREVIEW_MAX_SIDE} px",
            size.width, size.height
        ));
    }
    Ok(ThemePreview {
        path: file_name.to_owned(),
        sha256: hex::encode(Sha256::digest(bytes)),
        size: bytes.len() as u32,
        width: size.width,
        height: size.height,
    })
}

fn check_preview_file(
    dir: &Path,
    file_name: &str,
    errors: &mut Vec<String>,
) -> Option<ThemePreview> {
    let path = dir.join(file_name);
    if !path.exists() {
        return None;
    }
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(err) => {
            errors.push(format!("{file_name}: cannot read: {err}"));
            return None;
        }
    };
    match validate_mini_preview_bytes(file_name, &bytes) {
        Ok(preview) => Some(preview),
        Err(err) => {
            errors.push(err);
            None
        }
    }
}

pub fn validate_mini_player_bundle_dir(dir: &Path) -> MiniPlayerBundleReport {
    let mut out = MiniPlayerBundleReport::default();
    let json_path = dir.join(MINI_PLAYER_FILE_NAME);
    if json_path.exists() {
        match std::fs::read(&json_path) {
            Ok(bytes) => {
                out.mini_player = Some(ThemeFile {
                    path: MINI_PLAYER_FILE_NAME.to_owned(),
                    sha256: hex::encode(Sha256::digest(&bytes)),
                    size: bytes.len() as u32,
                });
                let assets_dir = dir.join("assets");
                let (_, report) = validate_mini_player_bytes(&bytes, |name| {
                    std::fs::read(assets_dir.join(name)).ok()
                });
                out.assets = report.assets;
                out.errors.extend(
                    report
                        .errors
                        .into_iter()
                        .map(|m| format!("{MINI_PLAYER_FILE_NAME}: {m}")),
                );
                out.warnings.extend(
                    report
                        .warnings
                        .into_iter()
                        .map(|m| format!("{MINI_PLAYER_FILE_NAME}: {m}")),
                );
            }
            Err(err) => {
                out.errors
                    .push(format!("{MINI_PLAYER_FILE_NAME}: cannot read: {err}"));
            }
        }
    }
    out.mini_preview = check_preview_file(dir, MINI_PREVIEW_NORMAL_NAME, &mut out.errors);
    out.mini_preview_game = check_preview_file(dir, MINI_PREVIEW_GAME_NAME, &mut out.errors);
    out
}
