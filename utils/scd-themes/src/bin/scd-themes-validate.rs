use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};
use std::process::exit;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use scd_themes::catalog::{
    ThemeFile, file_url, index_url, local_name, parse_index, pick_description,
};
use scd_themes::css_guard::{GuardIssue, inspect_theme_css, normalize_url_value};
use scd_themes::css_rewrite::{resolve_custom_assets, rewrite_theme_asset_urls, strip_remote_css};
use scd_themes::css_tokens::{ascii_lower, tokenize};
use scd_themes::custom_assets::{is_safe_asset_file, safe_asset_name};
use scd_themes::rules;
use scd_themes::svg_guard::inspect_svg;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum Request {
    Rules,
    CheckRule {
        kind: String,
        value: String,
        max: Option<usize>,
    },
    CompareVersions {
        a: String,
        b: String,
    },
    SniffAssetType {
        bytes: String,
    },
    ImageSize {
        bytes: String,
    },
    InspectThemeCss {
        css: String,
        assets: Vec<String>,
    },
    InspectSvg {
        svg: String,
    },
    StripRemoteCss {
        css: String,
    },
    NormalizeUrlValue {
        value: String,
    },
    ListThemeAssets {
        css: String,
    },
    RewriteThemeAssetUrls {
        css: String,
        map: BTreeMap<String, String>,
    },
    Tokenize {
        css: String,
    },
    AsciiLower {
        text: String,
    },
    ResolveCustomAssets {
        css: String,
        base: String,
    },
    SafeAssetName {
        name: String,
    },
    IsSafeAssetFile {
        name: String,
    },
    ParseIndex {
        json: Value,
        #[serde(rename = "appVersion")]
        app_version: String,
    },
    FileUrl {
        base: String,
        rev: String,
        id: String,
        path: String,
    },
    IndexUrl {
        base: String,
    },
    LocalName {
        file: ThemeFile,
    },
    PickDescription {
        description: BTreeMap<String, String>,
        lang: String,
    },
}

fn main() {
    let request = match read_request() {
        Ok(req) => req,
        Err(error) => {
            eprintln!("scd-themes-validate: {error}");
            exit(2);
        }
    };
    let response = match dispatch(request) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("scd-themes-validate: {error}");
            exit(1);
        }
    };
    println!("{response}");
}

fn read_request() -> Result<Request, String> {
    if std::env::args().nth(1).as_deref() == Some("rules") {
        return Ok(Request::Rules);
    }
    let mut raw = String::new();
    io::stdin()
        .read_to_string(&mut raw)
        .map_err(|err| err.to_string())?;
    serde_json::from_str(&raw).map_err(|err| err.to_string())
}

fn dispatch(req: Request) -> Result<Value, String> {
    match req {
        Request::Rules => Ok(rules_json()),
        Request::CheckRule { kind, value, max } => check_rule(&kind, &value, max),
        Request::CompareVersions { a, b } => Ok(json!(rules::compare_versions(&a, &b) as i8)),
        Request::SniffAssetType { bytes } => {
            let raw = decode_b64(&bytes)?;
            Ok(json!(
                rules::sniff_asset_type(&raw).map(|kind| kind.as_str())
            ))
        }
        Request::ImageSize { bytes } => {
            let raw = decode_b64(&bytes)?;
            Ok(json!(rules::image_size(&raw).map(
                |size| json!({ "width": size.width, "height": size.height })
            )))
        }
        Request::InspectThemeCss { css, assets } => {
            let refs: Vec<&str> = assets.iter().map(String::as_str).collect();
            let report = inspect_theme_css(&css, &refs);
            Ok(json!({
                "errors": report.errors.iter().map(issue_json).collect::<Vec<_>>(),
                "warnings": report.warnings.iter().map(issue_json).collect::<Vec<_>>(),
                "assets": report.assets,
            }))
        }
        Request::InspectSvg { svg } => {
            let report = inspect_svg(&svg);
            Ok(json!({
                "errors": report.errors,
                "warnings": report.warnings,
            }))
        }
        Request::StripRemoteCss { css } => {
            let out = strip_remote_css(&css);
            Ok(json!({ "css": out.css, "blocked": out.blocked }))
        }
        Request::NormalizeUrlValue { value } => Ok(json!(normalize_url_value(&value))),
        Request::ListThemeAssets { css } => {
            let mut found = BTreeSet::new();
            let found_cell = std::cell::RefCell::new(&mut found);
            let _ = rewrite_theme_asset_urls(&css, |name| {
                found_cell.borrow_mut().insert(name.to_owned());
                name.to_owned()
            });
            Ok(json!(found.into_iter().collect::<Vec<_>>()))
        }
        Request::RewriteThemeAssetUrls { css, map } => {
            let out = rewrite_theme_asset_urls(&css, |name| {
                map.get(name)
                    .cloned()
                    .unwrap_or_else(|| format!("assets/{name}"))
            });
            Ok(json!(out))
        }
        Request::Tokenize { css } => {
            let scan = tokenize(&css);
            let tokens: Vec<Value> = scan
                .tokens
                .iter()
                .map(|tok| {
                    json!({
                        "type": tok.kind.as_str(),
                        "start": tok.start,
                        "end": tok.end,
                        "value": tok.value,
                        "line": tok.line,
                        "column": tok.column,
                    })
                })
                .collect();
            let problems: Vec<Value> = scan
                .problems
                .iter()
                .map(|p| json!({ "offset": p.offset, "message": p.message }))
                .collect();
            Ok(json!({ "tokens": tokens, "problems": problems }))
        }
        Request::AsciiLower { text } => Ok(json!(ascii_lower(&text))),
        Request::ResolveCustomAssets { css, base } => Ok(json!(resolve_custom_assets(&css, &base))),
        Request::SafeAssetName { name } => Ok(json!(
            safe_asset_name(&name).map(|(base, ext)| json!({ "base": base, "ext": ext }))
        )),
        Request::IsSafeAssetFile { name } => Ok(json!(is_safe_asset_file(&name))),
        Request::ParseIndex {
            json: raw,
            app_version,
        } => {
            Ok(serde_json::to_value(parse_index(&raw, &app_version))
                .map_err(|err| err.to_string())?)
        }
        Request::FileUrl {
            base,
            rev,
            id,
            path,
        } => Ok(json!(file_url(&base, &rev, &id, &path))),
        Request::IndexUrl { base } => Ok(json!(index_url(&base))),
        Request::LocalName { file } => Ok(json!(local_name(&file))),
        Request::PickDescription { description, lang } => {
            Ok(json!(pick_description(&description, &lang)))
        }
    }
}

fn check_rule(kind: &str, value: &str, max: Option<usize>) -> Result<Value, String> {
    let ok = match kind {
        "theme_id" => rules::is_theme_id(value),
        "theme_asset_name" => rules::is_theme_asset_name(value),
        "theme_path" => rules::is_theme_path(value),
        "sha256" => rules::is_sha256(value),
        "git_rev" => rules::is_git_rev(value),
        "semver" => rules::is_semver(value),
        "hex_color" => rules::is_hex_color(value),
        "github_login" => rules::is_github_login(value),
        "clean_text" => rules::is_clean_text(value, max.ok_or("missing max for clean_text")?),
        other => return Err(format!("unknown rule kind: {other}")),
    };
    Ok(json!(ok))
}

fn decode_b64(encoded: &str) -> Result<Vec<u8>, String> {
    STANDARD.decode(encoded).map_err(|err| err.to_string())
}

fn issue_json(issue: &GuardIssue) -> Value {
    json!({
        "code": issue.code.as_str(),
        "line": issue.line,
        "column": issue.column,
        "message": issue.message,
    })
}

fn rules_json() -> Value {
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
