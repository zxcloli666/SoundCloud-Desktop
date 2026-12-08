use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::Arc;

use cosmic_text::{Buffer, FontSystem, Metrics, SwashCache, fontdb};
use lru::LruCache;
use tiny_skia::{FilterQuality, Mask, Pixmap, PixmapPaint, Transform};

use crate::color::Color;
use crate::effect_cache::{ByteLru, CacheBucketStats, DEFAULT_TEXT_BITMAP_BYTES, pixmap_bytes};
use crate::error::PaintError;
use crate::glyph_blit::blit_glyph;
use crate::text::TextLayer;
use crate::text_layout::{
    LayoutKey, build_attrs, layout_text, map_text_point, measure_single_line, text_transform_scale,
    to_cosmic_align,
};

pub struct FontRegistry {
    font_system: FontSystem,
    swash_cache: SwashCache,
    layout_cache: LruCache<LayoutKey, Arc<Buffer>>,
    bitmap_cache: ByteLru<u64, Arc<Pixmap>>,
    revision: u64,
}

impl Default for FontRegistry {
    fn default() -> Self {
        Self::new_system()
    }
}

impl FontRegistry {
    pub fn new_system() -> Self {
        Self::new_system_with_limit(DEFAULT_TEXT_BITMAP_BYTES)
    }

    pub(crate) fn new_system_with_limit(bitmap_max_bytes: usize) -> Self {
        Self {
            font_system: FontSystem::new(),
            swash_cache: SwashCache::new(),
            layout_cache: LruCache::new(NonZeroUsize::new(128).unwrap()),
            bitmap_cache: ByteLru::new(bitmap_max_bytes.max(64 * 1024)),
            revision: 1,
        }
    }

    pub fn empty() -> Self {
        Self::empty_with_limit(DEFAULT_TEXT_BITMAP_BYTES)
    }

    pub(crate) fn empty_with_limit(bitmap_max_bytes: usize) -> Self {
        let db = fontdb::Database::new();
        Self {
            font_system: FontSystem::new_with_locale_and_db("en-US".to_string(), db),
            swash_cache: SwashCache::new(),
            layout_cache: LruCache::new(NonZeroUsize::new(128).unwrap()),
            bitmap_cache: ByteLru::new(bitmap_max_bytes.max(64 * 1024)),
            revision: 1,
        }
    }

    pub fn load_font_bytes(&mut self, bytes: Vec<u8>) {
        self.font_system.db_mut().load_font_data(bytes);
        self.bump_rev();
    }

    pub fn load_font_bytes_with_families(&mut self, bytes: Vec<u8>) -> Vec<String> {
        let ids = self
            .font_system
            .db_mut()
            .load_font_source(fontdb::Source::Binary(Arc::new(bytes)));
        let mut families = Vec::new();
        for id in ids {
            if let Some(face) = self.font_system.db().face(id) {
                for (name, _) in &face.families {
                    if !families.contains(name) {
                        families.push(name.clone());
                    }
                }
            }
        }
        self.bump_rev();
        families
    }

    pub fn measure_line_width(&mut self, layer: &TextLayer) -> f32 {
        measure_single_line(&mut self.font_system, layer)
    }

    pub fn load_font_file(&mut self, path: impl AsRef<Path>) -> Result<(), PaintError> {
        self.font_system
            .db_mut()
            .load_font_file(path.as_ref())
            .map_err(|e| PaintError::FontLoad(e.to_string()))?;
        self.bump_rev();
        Ok(())
    }

    pub fn set_sans_serif_family(&mut self, family: impl Into<String>) {
        self.font_system.db_mut().set_sans_serif_family(family);
        self.bump_rev();
    }

    pub fn set_monospace_family(&mut self, family: impl Into<String>) {
        self.font_system.db_mut().set_monospace_family(family);
        self.bump_rev();
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub(crate) fn bitmap_stats(&self) -> CacheBucketStats {
        self.bitmap_cache.stats()
    }

    fn bump_rev(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.bitmap_cache.clear();
    }

    pub fn draw_text(
        &mut self,
        target: &mut Pixmap,
        layer: &TextLayer,
        color: Color,
        transform: Transform,
        clip_mask: Option<&Mask>,
    ) {
        if layer.text.is_empty() || layer.rect.is_empty() || layer.size <= 0.0 || color.a == 0 {
            return;
        }
        let scale = text_transform_scale(transform);
        let font_size = (layer.size * scale).max(1.0);
        let line_height = layer
            .line_height
            .map(|h| h * scale)
            .unwrap_or(font_size * 1.25)
            .max(font_size);
        let box_w = (layer.rect.width * scale).max(1.0);
        let box_h = (layer.rect.height * scale).max(line_height);
        let layout_key = LayoutKey::new(layer, font_size, line_height, box_w, box_h, self.revision);
        let max_lines = layer.max_lines.unwrap_or(usize::MAX);
        let has_rotation = transform.kx.abs() > 1e-4 || transform.ky.abs() > 1e-4;

        if has_rotation {
            let pw = box_w.ceil().max(1.0) as u32;
            let ph = (layer.rect.height * scale).ceil().max(1.0) as u32;
            let Some(local) =
                self.cached_bitmap(layer, &layout_key, (0.0, 0.0), pw, ph, color, max_lines)
            else {
                return;
            };
            let draw_tf = transform
                .pre_translate(layer.rect.x, layer.rect.y)
                .pre_scale(layer.rect.width / pw as f32, layer.rect.height / ph as f32);
            let paint = PixmapPaint {
                quality: FilterQuality::Bilinear,
                ..PixmapPaint::default()
            };
            target.draw_pixmap(0, 0, local.as_ref().as_ref(), &paint, draw_tf, clip_mask);
            return;
        }

        let origin = map_text_point(transform, layer.rect.x, layer.rect.y);
        let ox = origin.0.floor() as i32;
        let oy = origin.1.floor() as i32;
        let x1 = (origin.0 + box_w).ceil() as i32;
        let y1 = (origin.1 + layer.rect.height * scale).ceil() as i32;
        if x1 <= 0 || y1 <= 0 || ox >= target.width() as i32 || oy >= target.height() as i32 {
            return;
        }
        let pw = (x1 - ox).max(1) as u32;
        let ph = (y1 - oy).max(1) as u32;
        let frac = (origin.0 - ox as f32, origin.1 - oy as f32);
        let Some(bm) = self.cached_bitmap(layer, &layout_key, frac, pw, ph, color, max_lines)
        else {
            return;
        };
        crate::blit::blit_premul(target, bm.as_ref(), ox, oy, 1.0, clip_mask);
    }

    #[allow(clippy::too_many_arguments)]
    fn cached_bitmap(
        &mut self,
        layer: &TextLayer,
        layout_key: &LayoutKey,
        frac: (f32, f32),
        pw: u32,
        ph: u32,
        color: Color,
        max_lines: usize,
    ) -> Option<Arc<Pixmap>> {
        let fx = (frac.0 * 4.0).round() as i32;
        let fy = (frac.1 * 4.0).round() as i32;
        let mut h = DefaultHasher::new();
        layout_key.hash(&mut h);
        (pw, ph, fx, fy, color).hash(&mut h);
        let key = h.finish();
        if let Some(hit) = self.bitmap_cache.get(&key) {
            return Some(Arc::clone(hit));
        }
        let buffer = self.cached_layout(layer, layout_key);
        let mut local = Pixmap::new(pw, ph)?;
        self.rasterize_buffer(
            &mut local,
            &buffer,
            frac,
            (0, 0, pw as i32, ph as i32),
            color,
            max_lines,
            None,
        );
        let bytes = pixmap_bytes(&local);
        let arc = Arc::new(local);
        self.bitmap_cache.insert(key, Arc::clone(&arc), bytes);
        Some(arc)
    }

    fn cached_layout(&mut self, layer: &TextLayer, key: &LayoutKey) -> Arc<Buffer> {
        if let Some(hit) = self.layout_cache.get(key) {
            return Arc::clone(hit);
        }
        let attrs = build_attrs(layer);
        let align = Some(to_cosmic_align(layer.align));
        let font_size = f32::from_bits(key.size_bits);
        let line_height = f32::from_bits(key.line_h_bits);
        let box_w = f32::from_bits(key.width_bits);
        let box_h = f32::from_bits(key.height_bits);
        let metrics = Metrics::new(font_size, line_height);
        let buf = Arc::new(layout_text(
            &mut self.font_system,
            &layer.text,
            metrics,
            box_w,
            box_h,
            &attrs,
            align,
            layer.max_lines,
            layer.overflow,
        ));
        self.layout_cache.put(key.clone(), Arc::clone(&buf));
        buf
    }

    #[allow(clippy::too_many_arguments)]
    fn rasterize_buffer(
        &mut self,
        target: &mut Pixmap,
        buffer: &Buffer,
        origin: (f32, f32),
        clip_rect: (i32, i32, i32, i32),
        color: Color,
        max_lines: usize,
        clip_mask: Option<&Mask>,
    ) {
        for (line_idx, run) in buffer.layout_runs().enumerate() {
            if line_idx >= max_lines {
                break;
            }
            for glyph in run.glyphs {
                let physical = glyph.physical((origin.0, origin.1 + run.line_y), 1.0);
                let Some(img) = self
                    .swash_cache
                    .get_image(&mut self.font_system, physical.cache_key)
                    .as_ref()
                else {
                    continue;
                };
                if img.placement.width == 0 || img.placement.height == 0 {
                    continue;
                }
                let gx = physical.x + img.placement.left;
                let gy = physical.y - img.placement.top;
                blit_glyph(target, img, gx, gy, color, clip_rect, clip_mask);
            }
        }
    }
}
