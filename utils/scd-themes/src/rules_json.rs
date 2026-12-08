use serde_json::{Value, json};

use crate::mini_player::limits::mini_player_limits_json;
use crate::rules;

pub fn rules_json() -> Value {
    json!({
        "limits": {
            "cssBytes": rules::CSS_MAX_BYTES,
            "dataUriChars": rules::DATA_URI_MAX_CHARS,
            "assetBytes": rules::ASSET_MAX_BYTES,
            "assetsTotalBytes": rules::ASSETS_TOTAL_MAX_BYTES,
            "assetsCount": rules::ASSETS_MAX_COUNT,
            "assetMaxSide": rules::ASSET_MAX_SIDE,
            "previewBytes": rules::PREVIEW_MAX_BYTES,
            "previewMinWidth": rules::PREVIEW_MIN_WIDTH,
            "previewMaxWidth": rules::PREVIEW_MAX_WIDTH,
            "previewMinAspect": rules::PREVIEW_MIN_ASPECT,
            "previewMaxAspect": rules::PREVIEW_MAX_ASPECT,
            "indexBytes": rules::INDEX_MAX_BYTES,
        },
        "miniPlayer": mini_player_limits_json(),
        "textLimits": {
            "name": rules::NAME_MAX_CHARS,
            "description": rules::DESCRIPTION_MAX_CHARS,
            "authorName": rules::AUTHOR_NAME_MAX_CHARS,
        },
        "reservedIds": rules::THEME_RESERVED_IDS,
        "previewPaths": rules::THEME_PREVIEW_PATHS,
        "licenses": rules::THEME_LICENSES,
        "langs": rules::THEME_LANGS,
        "fonts": rules::THEME_FONTS,
        "schemes": rules::THEME_SCHEMES,
        "patterns": {
            "themeId": rules::THEME_ID_PATTERN,
            "themeAssetName": rules::THEME_ASSET_NAME_PATTERN,
            "sha256": rules::SHA256_PATTERN,
            "gitRev": rules::GIT_REV_PATTERN,
            "semver": rules::SEMVER_PATTERN,
            "hexColor": rules::HEX_COLOR_PATTERN,
            "githubLogin": rules::GITHUB_LOGIN_PATTERN,
        },
    })
}
