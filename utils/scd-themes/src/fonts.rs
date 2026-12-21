use std::path::{Path, PathBuf};

use scd_settings::{InterfaceFont, clean_font_name};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const FONTS_ROUTE: &str = "fonts";
pub const FONTS_URL_PREFIX: &str = "/m/fonts/";
pub const FONT_EXTENSIONS: [&str; 4] = ["ttf", "otf", "woff", "woff2"];
pub const FONT_MAX_BYTES: usize = 20 * 1024 * 1024;

const FALLBACK_STACK: &str =
    "\"Inter\", \"SF Pro Display\", -apple-system, BlinkMacSystemFont, system-ui, sans-serif";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct FontSlice {
    pub font: InterfaceFont,
    pub family: String,
    pub stack: String,
    pub custom_name: String,
    pub custom_file: String,
    pub custom_url: Option<String>,
    pub overridden_by_theme: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedFont {
    pub family: String,
    pub file_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontImportError {
    Invalid,
    TooLarge,
    Io,
}

pub fn fonts_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("fonts")
}

pub fn interface_font_from_theme(raw: &str) -> Option<InterfaceFont> {
    match raw {
        "inter" => Some(InterfaceFont::Inter),
        "manrope" => Some(InterfaceFont::Manrope),
        "onest" => Some(InterfaceFont::Onest),
        "golos" => Some(InterfaceFont::Golos),
        "montserrat" => Some(InterfaceFont::Montserrat),
        "rubik" => Some(InterfaceFont::Rubik),
        "nunito" => Some(InterfaceFont::Nunito),
        "raleway" => Some(InterfaceFont::Raleway),
        "comfortaa" => Some(InterfaceFont::Comfortaa),
        "system" => Some(InterfaceFont::System),
        _ => None,
    }
}

pub const BUNDLED_FONTS: [InterfaceFont; 10] = [
    InterfaceFont::Inter,
    InterfaceFont::Manrope,
    InterfaceFont::Onest,
    InterfaceFont::Golos,
    InterfaceFont::Montserrat,
    InterfaceFont::Rubik,
    InterfaceFont::Nunito,
    InterfaceFont::Raleway,
    InterfaceFont::Comfortaa,
    InterfaceFont::System,
];

pub fn bundled_label(font: InterfaceFont) -> &'static str {
    match font {
        InterfaceFont::Inter => "Inter",
        InterfaceFont::Manrope => "Manrope",
        InterfaceFont::Onest => "Onest",
        InterfaceFont::Golos => "Golos Text",
        InterfaceFont::Montserrat => "Montserrat",
        InterfaceFont::Rubik => "Rubik",
        InterfaceFont::Nunito => "Nunito",
        InterfaceFont::Raleway => "Raleway",
        InterfaceFont::Comfortaa => "Comfortaa",
        InterfaceFont::System => "System",
        InterfaceFont::Custom => "Custom",
    }
}

pub fn bundled_family(font: InterfaceFont) -> Option<&'static str> {
    match font {
        InterfaceFont::Inter => Some("\"Inter\""),
        InterfaceFont::Manrope => Some("\"Manrope Variable\", \"Manrope\""),
        InterfaceFont::Onest => Some("\"Onest Variable\", \"Onest\""),
        InterfaceFont::Golos => Some("\"Golos Text Variable\", \"Golos Text\""),
        InterfaceFont::Montserrat => Some("\"Montserrat Variable\", \"Montserrat\""),
        InterfaceFont::Rubik => Some("\"Rubik Variable\", \"Rubik\""),
        InterfaceFont::Nunito => Some("\"Nunito Variable\", \"Nunito\""),
        InterfaceFont::Raleway => Some("\"Raleway Variable\", \"Raleway\""),
        InterfaceFont::Comfortaa => Some("\"Comfortaa Variable\", \"Comfortaa\""),
        InterfaceFont::System => Some("system-ui, -apple-system, BlinkMacSystemFont, \"Segoe UI\""),
        InterfaceFont::Custom => None,
    }
}

pub fn font_family_of(font: InterfaceFont, custom_name: &str) -> Option<String> {
    if font == InterfaceFont::Custom {
        let clean = clean_font_name(custom_name);
        (!clean.is_empty()).then(|| format!("\"{clean}\""))
    } else {
        bundled_family(font).map(str::to_owned)
    }
}

pub fn font_stack(font: InterfaceFont, custom_name: &str) -> String {
    match font_family_of(font, custom_name) {
        Some(family) if font != InterfaceFont::Inter => format!("{family}, {FALLBACK_STACK}"),
        _ => FALLBACK_STACK.to_owned(),
    }
}

pub fn build_font_slice(
    settings_font: InterfaceFont,
    custom_name: &str,
    custom_file: &str,
    theme_font: Option<&str>,
    theme_name: Option<&str>,
) -> FontSlice {
    let theme_override = theme_font.and_then(interface_font_from_theme);
    let (effective_font, effective_name, effective_file, overridden_by_theme) = match theme_override
    {
        Some(font) => (
            font,
            String::new(),
            String::new(),
            theme_name.map(str::to_owned),
        ),
        None => (
            settings_font,
            clean_font_name(custom_name),
            custom_file.to_owned(),
            None,
        ),
    };
    let family =
        font_family_of(effective_font, &effective_name).unwrap_or_else(|| "\"Inter\"".to_owned());
    let stack = font_stack(effective_font, &effective_name);
    let custom_url = (effective_font == InterfaceFont::Custom
        && !effective_file.is_empty()
        && is_safe_font_file(&effective_file))
    .then(|| format!("{FONTS_URL_PREFIX}{effective_file}"));
    FontSlice {
        font: effective_font,
        family,
        stack,
        custom_name: effective_name,
        custom_file: effective_file,
        custom_url,
        overridden_by_theme,
    }
}

pub fn is_safe_font_file(name: &str) -> bool {
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") {
        return false;
    }
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    !stem.is_empty() && FONT_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str())
}

pub fn sniff_font_bytes(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() < 4 {
        return None;
    }
    match &bytes[0..4] {
        b"\x00\x01\x00\x00" | b"true" | b"ttcf" => Some("ttf"),
        b"OTTO" => Some("otf"),
        b"wOFF" => Some("woff"),
        b"wOF2" => Some("woff2"),
        _ => None,
    }
}

pub fn import_font_from_path(
    dir: &Path,
    source_path: &Path,
) -> Result<ImportedFont, FontImportError> {
    let file_name = source_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or(FontImportError::Invalid)?;
    let (stem, raw_ext) = file_name.rsplit_once('.').ok_or(FontImportError::Invalid)?;
    let ext = raw_ext.to_ascii_lowercase();
    if !FONT_EXTENSIONS.contains(&ext.as_str()) {
        return Err(FontImportError::Invalid);
    }
    let spaced: String = stem
        .chars()
        .map(|c| if c == '-' || c == '_' { ' ' } else { c })
        .collect();
    let family = clean_font_name(&spaced);
    if family.is_empty() {
        return Err(FontImportError::Invalid);
    }
    let meta = std::fs::metadata(source_path).map_err(|_| FontImportError::Io)?;
    if meta.len() == 0 || meta.len() as usize > FONT_MAX_BYTES {
        return Err(FontImportError::TooLarge);
    }
    let data = std::fs::read(source_path).map_err(|_| FontImportError::Io)?;
    if data.is_empty() || data.len() > FONT_MAX_BYTES {
        return Err(FontImportError::TooLarge);
    }
    let detected = sniff_font_bytes(&data).ok_or(FontImportError::Invalid)?;
    let matches_ext = match ext.as_str() {
        "ttf" | "otf" => matches!(detected, "ttf" | "otf"),
        "woff" => detected == "woff",
        "woff2" => detected == "woff2",
        _ => false,
    };
    if !matches_ext {
        return Err(FontImportError::Invalid);
    }
    let safe_stem: String = family.split_whitespace().collect::<Vec<_>>().join("-");
    let stored_name = format!("{safe_stem}.{ext}");
    if !is_safe_font_file(&stored_name) {
        return Err(FontImportError::Invalid);
    }
    std::fs::create_dir_all(dir).map_err(|_| FontImportError::Io)?;
    let target = dir.join(&stored_name);
    let tmp = dir.join(format!("{stored_name}.tmp"));
    std::fs::write(&tmp, &data).map_err(|_| FontImportError::Io)?;
    if std::fs::rename(&tmp, &target).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return Err(FontImportError::Io);
    }
    Ok(ImportedFont {
        family,
        file_name: stored_name,
    })
}

pub fn remove_font_file(dir: &Path, file_name: &str) {
    if !is_safe_font_file(file_name) {
        return;
    }
    let _ = std::fs::remove_file(dir.join(file_name));
}
