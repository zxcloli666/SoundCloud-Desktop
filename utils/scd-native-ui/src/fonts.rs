use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use scd_paint::{FontFamily, FontRegistry};
use scd_settings::{InterfaceFont, clean_font_name};
use scd_themes::fonts::{FontSlice, sniff_font_bytes};

pub type BundledFontSource = Arc<dyn Fn(&str) -> Vec<Vec<u8>> + Send + Sync>;

pub struct FontLoader {
    bundled_source: Option<BundledFontSource>,
    extra_dirs: Vec<PathBuf>,
    loaded_hashes: HashSet<u64>,
    loaded_families: HashMap<String, String>,
}

impl Default for FontLoader {
    fn default() -> Self {
        Self::new(None)
    }
}

impl FontLoader {
    pub fn new(bundled_source: Option<BundledFontSource>) -> Self {
        Self {
            bundled_source,
            extra_dirs: default_dev_font_dirs(),
            loaded_hashes: HashSet::new(),
            loaded_families: HashMap::new(),
        }
    }

    pub fn add_search_dir(&mut self, dir: PathBuf) {
        if !self.extra_dirs.contains(&dir) {
            self.extra_dirs.push(dir);
        }
    }

    pub fn load_file(&mut self, fonts: &mut FontRegistry, path: &Path) -> Option<String> {
        let key = format!("file:{}", path.display());
        if let Some(fam) = self.loaded_families.get(&key) {
            return Some(fam.clone());
        }
        let raw = std::fs::read(path).ok()?;
        let fam = self.load_raw_bytes(fonts, &raw)?;
        self.loaded_families.insert(key, fam.clone());
        Some(fam)
    }

    pub fn load_raw_bytes(&mut self, fonts: &mut FontRegistry, raw: &[u8]) -> Option<String> {
        let mut h = DefaultHasher::new();
        raw.hash(&mut h);
        let hash = h.finish();
        if self.loaded_hashes.contains(&hash) {
            return self.loaded_families.get(&format!("hash:{hash}")).cloned();
        }
        let sfnt = decode_font_bytes(raw)?;
        let families = fonts.load_font_bytes_with_families(sfnt);
        self.loaded_hashes.insert(hash);
        let first = families.into_iter().next();
        if let Some(ref fam) = first {
            self.loaded_families
                .insert(format!("hash:{hash}"), fam.clone());
        }
        first
    }

    pub fn sync_from_theme(
        &mut self,
        fonts: &mut FontRegistry,
        slice: &FontSlice,
        theme_font_files: &[PathBuf],
        custom_font_path: Option<&Path>,
    ) -> FontFamily {
        let mut theme_family = None;
        for path in theme_font_files {
            if let Some(fam) = self.load_file(fonts, path)
                && theme_family.is_none()
            {
                theme_family = Some(fam);
            }
        }

        if slice.font == InterfaceFont::Custom {
            if let Some(path) = custom_font_path
                && let Some(fam) = self.load_file(fonts, path)
            {
                return FontFamily::Named(fam);
            }
            let clean = clean_font_name(&slice.custom_name);
            if !clean.is_empty() {
                return FontFamily::Named(clean);
            }
            return FontFamily::SansSerif;
        }

        if slice.font == InterfaceFont::System {
            if let Some(fam) = theme_family {
                return FontFamily::Named(fam);
            }
            return FontFamily::SansSerif;
        }

        if let Some(fam) = self.ensure_bundled(fonts, slice.font) {
            return FontFamily::Named(fam);
        }

        if let Some(fam) = theme_family {
            return FontFamily::Named(fam);
        }

        FontFamily::SansSerif
    }

    fn ensure_bundled(&mut self, fonts: &mut FontRegistry, font: InterfaceFont) -> Option<String> {
        let prefix = font_asset_prefix(font)?;
        let key = format!("bundled:{prefix}");
        if let Some(fam) = self.loaded_families.get(&key) {
            return Some(fam.clone());
        }
        let mut blobs = Vec::new();
        if let Some(src) = &self.bundled_source {
            blobs.extend(src(prefix));
        }
        if blobs.is_empty() {
            blobs.extend(scan_dev_font_files(&self.extra_dirs, prefix));
        }
        let mut discovered = None;
        for raw in blobs {
            if let Some(fam) = self.load_raw_bytes(fonts, &raw)
                && discovered.is_none()
            {
                discovered = Some(fam);
            }
        }
        if let Some(ref fam) = discovered {
            self.loaded_families.insert(key, fam.clone());
        }
        discovered
    }
}

pub fn decode_font_bytes(raw: &[u8]) -> Option<Vec<u8>> {
    match sniff_font_bytes(raw)? {
        "ttf" | "otf" => Some(raw.to_vec()),
        "woff" => wuff::decompress_woff1(raw).ok(),
        "woff2" => wuff::decompress_woff2(raw).ok(),
        _ => None,
    }
}

pub fn font_asset_prefix(font: InterfaceFont) -> Option<&'static str> {
    match font {
        InterfaceFont::Inter => Some("inter"),
        InterfaceFont::Manrope => Some("manrope"),
        InterfaceFont::Onest => Some("onest"),
        InterfaceFont::Golos => Some("golos-text"),
        InterfaceFont::Montserrat => Some("montserrat"),
        InterfaceFont::Rubik => Some("rubik"),
        InterfaceFont::Nunito => Some("nunito"),
        InterfaceFont::Raleway => Some("raleway"),
        InterfaceFont::Comfortaa => Some("comfortaa"),
        InterfaceFont::System | InterfaceFont::Custom => None,
    }
}

fn default_dev_font_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        for base in [cwd.as_path(), cwd.parent().unwrap_or(cwd.as_path())] {
            dirs.push(base.join("ui").join("dist").join("assets"));
            dirs.push(
                base.join("ui")
                    .join("node_modules")
                    .join("@fontsource-variable"),
            );
        }
    }
    if let Ok(manifest) = std::env::var("CARGO_MANIFEST_DIR") {
        let root = Path::new(&manifest);
        for ancestor in root.ancestors().take(4) {
            dirs.push(ancestor.join("ui").join("dist").join("assets"));
            dirs.push(
                ancestor
                    .join("ui")
                    .join("node_modules")
                    .join("@fontsource-variable"),
            );
        }
    }
    dirs
}

fn scan_dev_font_files(dirs: &[PathBuf], prefix: &str) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let want_prefix = format!("{prefix}-");
    for dir in dirs {
        if dir.ends_with("@fontsource-variable") {
            let pkg_files = dir.join(prefix).join("files");
            for subset in ["latin", "cyrillic"] {
                let candidate = pkg_files.join(format!("{prefix}-{subset}-wght-normal.woff2"));
                if let Ok(bytes) = std::fs::read(&candidate) {
                    out.push(bytes);
                }
            }
            if !out.is_empty() {
                return out;
            }
            continue;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(s) = name.to_str() else { continue };
            if s.starts_with(&want_prefix)
                && s.contains("-wght-normal")
                && s.ends_with(".woff2")
                && let Ok(bytes) = std::fs::read(entry.path())
            {
                out.push(bytes);
            }
        }
        if !out.is_empty() {
            return out;
        }
    }
    out
}
