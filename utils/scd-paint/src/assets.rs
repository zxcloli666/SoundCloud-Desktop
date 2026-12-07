use std::collections::HashMap;
use std::sync::Arc;

use image::{ImageFormat, RgbaImage};
use tiny_skia::{FillRule, Mask, Pixmap, Transform};

use crate::color::{Color, ImageFit};
use crate::effect_cache::{
    ByteLru, CacheBucketStats, DEFAULT_IMAGE_SCALED_BYTES, DEFAULT_SVG_RASTER_BYTES, pixmap_bytes,
};
use crate::error::PaintError;
use crate::geom::{CornerRadii, Rect};
use crate::image_ops::{apply_tint, fit_transform, render_fitted_image};
use crate::path::build_rrect_path;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ScaledKey {
    key: String,
    rev: u64,
    width: u32,
    height: u32,
    fit: ImageFit,
    radii: [u32; 4],
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct SvgRasterKey {
    key: String,
    rev: u64,
    width: u32,
    height: u32,
    fit: ImageFit,
    tint: Option<Color>,
}

struct ImageEntry {
    rev: u64,
    rgba: RgbaImage,
}

struct SvgEntry {
    rev: u64,
    tree: usvg::Tree,
}

pub struct ImageCache {
    next_rev: u64,
    images: HashMap<String, ImageEntry>,
    svgs: HashMap<String, SvgEntry>,
    scaled: ByteLru<ScaledKey, Arc<Pixmap>>,
    svg_rasters: ByteLru<SvgRasterKey, Arc<Pixmap>>,
}

impl Default for ImageCache {
    fn default() -> Self {
        Self::with_byte_limits(DEFAULT_IMAGE_SCALED_BYTES, DEFAULT_SVG_RASTER_BYTES)
    }
}

impl ImageCache {
    pub fn new(scaled_capacity: usize) -> Self {
        let scaled_bytes = scaled_capacity.max(8) * 256 * 1024;
        Self::with_byte_limits(scaled_bytes, DEFAULT_SVG_RASTER_BYTES)
    }

    pub fn with_byte_limits(scaled_max_bytes: usize, svg_max_bytes: usize) -> Self {
        Self {
            next_rev: 1,
            images: HashMap::new(),
            svgs: HashMap::new(),
            scaled: ByteLru::new(scaled_max_bytes.max(64 * 1024)),
            svg_rasters: ByteLru::new(svg_max_bytes.max(64 * 1024)),
        }
    }

    pub fn insert_encoded(
        &mut self,
        key: impl Into<String>,
        bytes: &[u8],
    ) -> Result<(), PaintError> {
        let format =
            image::guess_format(bytes).map_err(|e| PaintError::ImageDecode(e.to_string()))?;
        if !matches!(
            format,
            ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP
        ) {
            return Err(PaintError::ImageDecode(format!(
                "unsupported format: {format:?}"
            )));
        }
        let img = image::load_from_memory_with_format(bytes, format)
            .map_err(|e| PaintError::ImageDecode(e.to_string()))?
            .to_rgba8();
        self.insert_rgba_image(key.into(), img);
        Ok(())
    }

    pub fn insert_rgba(
        &mut self,
        key: impl Into<String>,
        width: u32,
        height: u32,
        straight_rgba: Vec<u8>,
    ) -> Result<(), PaintError> {
        let img = RgbaImage::from_raw(width, height, straight_rgba)
            .ok_or_else(|| PaintError::ImageDecode("rgba length mismatch".to_string()))?;
        self.insert_rgba_image(key.into(), img);
        Ok(())
    }

    pub fn insert_svg(&mut self, key: impl Into<String>, bytes: &[u8]) -> Result<(), PaintError> {
        let opt = usvg::Options::default();
        let tree =
            usvg::Tree::from_data(bytes, &opt).map_err(|e| PaintError::SvgParse(e.to_string()))?;
        let rev = self.bump_rev();
        self.svgs.insert(key.into(), SvgEntry { rev, tree });
        Ok(())
    }

    pub fn remove(&mut self, key: &str) {
        self.images.remove(key);
        self.svgs.remove(key);
        self.bump_rev();
    }

    pub fn clear(&mut self) {
        self.images.clear();
        self.svgs.clear();
        self.scaled.clear();
        self.svg_rasters.clear();
        self.bump_rev();
    }

    pub fn revision(&self) -> u64 {
        self.next_rev
    }

    pub fn key_revision(&self, key: &str) -> u64 {
        self.images
            .get(key)
            .map(|e| e.rev)
            .or_else(|| self.svgs.get(key).map(|e| e.rev))
            .unwrap_or(0)
    }

    pub fn image_count(&self) -> usize {
        self.images.len()
    }

    pub fn svg_count(&self) -> usize {
        self.svgs.len()
    }

    pub(crate) fn scaled_stats(&self) -> CacheBucketStats {
        self.scaled.stats()
    }

    pub(crate) fn svg_stats(&self) -> CacheBucketStats {
        self.svg_rasters.stats()
    }

    pub fn get_image_pixmap(
        &mut self,
        key: &str,
        width: u32,
        height: u32,
        fit: ImageFit,
    ) -> Option<Arc<Pixmap>> {
        self.get_image_pixmap_rounded(key, width, height, fit, CornerRadii::ZERO)
    }

    pub(crate) fn get_image_pixmap_rounded(
        &mut self,
        key: &str,
        width: u32,
        height: u32,
        fit: ImageFit,
        radii_px: CornerRadii,
    ) -> Option<Arc<Pixmap>> {
        if width == 0 || height == 0 {
            return None;
        }
        let entry = self.images.get(key)?;
        let cache_key = ScaledKey {
            key: key.to_string(),
            rev: entry.rev,
            width,
            height,
            fit,
            radii: [
                radii_px.top_left.to_bits(),
                radii_px.top_right.to_bits(),
                radii_px.bottom_right.to_bits(),
                radii_px.bottom_left.to_bits(),
            ],
        };
        if let Some(hit) = self.scaled.get(&cache_key) {
            return Some(Arc::clone(hit));
        }
        let mut pm = render_fitted_image(&entry.rgba, width, height, fit)?;
        if !radii_px.is_zero()
            && let Some(path) =
                build_rrect_path(Rect::new(0.0, 0.0, width as f32, height as f32), radii_px)
            && let Some(mut mask) = Mask::new(width, height)
        {
            mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
            apply_alpha_mask(&mut pm, mask.data());
        }
        let bytes = pixmap_bytes(&pm);
        let pixmap = Arc::new(pm);
        self.scaled.insert(cache_key, Arc::clone(&pixmap), bytes);
        Some(pixmap)
    }

    pub fn get_svg_pixmap(
        &mut self,
        key: &str,
        width: u32,
        height: u32,
        fit: ImageFit,
        tint: Option<Color>,
    ) -> Option<Arc<Pixmap>> {
        if width == 0 || height == 0 {
            return None;
        }
        let entry = self.svgs.get(key)?;
        let cache_key = SvgRasterKey {
            key: key.to_string(),
            rev: entry.rev,
            width,
            height,
            fit,
            tint,
        };
        if let Some(hit) = self.svg_rasters.get(&cache_key) {
            return Some(Arc::clone(hit));
        }
        let mut pixmap = Pixmap::new(width, height)?;
        let src = entry.tree.size();
        let tf = fit_transform(src.width(), src.height(), width as f32, height as f32, fit);
        resvg::render(&entry.tree, tf, &mut pixmap.as_mut());
        if let Some(color) = tint {
            apply_tint(&mut pixmap, color);
        }
        let bytes = pixmap_bytes(&pixmap);
        let arc = Arc::new(pixmap);
        self.svg_rasters.insert(cache_key, Arc::clone(&arc), bytes);
        Some(arc)
    }

    fn insert_rgba_image(&mut self, key: String, rgba: RgbaImage) {
        let rev = self.bump_rev();
        self.images.insert(key, ImageEntry { rev, rgba });
    }

    fn bump_rev(&mut self) -> u64 {
        self.next_rev = self.next_rev.wrapping_add(1);
        self.next_rev
    }
}

pub(crate) fn apply_alpha_mask(pm: &mut Pixmap, mask: &[u8]) {
    for (px, &m) in pm
        .data_mut()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(mask.iter())
    {
        if m == 255 {
            continue;
        }
        if m == 0 {
            *px = [0, 0, 0, 0];
            continue;
        }
        let m16 = u16::from(m);
        px[0] = ((u16::from(px[0]) * m16 + 127) / 255) as u8;
        px[1] = ((u16::from(px[1]) * m16 + 127) / 255) as u8;
        px[2] = ((u16::from(px[2]) * m16 + 127) / 255) as u8;
        px[3] = ((u16::from(px[3]) * m16 + 127) / 255) as u8;
    }
}
