use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

use tiny_skia::{Pixmap, Transform};

use crate::assets::ImageCache;
use crate::blit::{copy_patch_into, expand_for_backdrop_blur, pixel_rect};
use crate::color::{Color, ColorResolver, Palette};
use crate::damage::DamageTracker;
use crate::effect_cache::{CacheLimits, CacheStats, EffectCache};
use crate::error::PaintError;
use crate::geom::Rect;
use crate::paint::{PaintCtx, paint_layer};
use crate::scene::{InteractionState, Scene};
use crate::text_render::FontRegistry;

#[derive(Debug, Clone, PartialEq)]
pub struct RenderReport {
    pub changed: bool,
    pub damage: Option<Rect>,
    pub next_deadline: Option<Duration>,
    pub width: u32,
    pub height: u32,
}

pub struct Renderer {
    fonts: FontRegistry,
    cache: ImageCache,
    effects: EffectCache,
    damage: DamageTracker,
    pixmap: Option<Pixmap>,
    render_count: u64,
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer {
    pub fn new() -> Self {
        Self::with_cache_limits(CacheLimits::default(), true)
    }

    pub fn without_system_fonts() -> Self {
        Self::with_cache_limits(CacheLimits::default(), false)
    }

    pub fn with_cache_limits(limits: CacheLimits, system_fonts: bool) -> Self {
        let fonts = if system_fonts {
            FontRegistry::new_system_with_limit(limits.text_bitmap_bytes)
        } else {
            FontRegistry::empty_with_limit(limits.text_bitmap_bytes)
        };
        Self {
            fonts,
            cache: ImageCache::with_byte_limits(limits.image_scaled_bytes, limits.svg_raster_bytes),
            effects: EffectCache::new(limits),
            damage: DamageTracker::default(),
            pixmap: None,
            render_count: 0,
        }
    }

    pub fn fonts(&mut self) -> &mut FontRegistry {
        &mut self.fonts
    }

    pub fn cache(&mut self) -> &mut ImageCache {
        &mut self.cache
    }

    pub fn cache_stats(&self) -> CacheStats {
        CacheStats {
            image_scaled: self.cache.scaled_stats(),
            svg_raster: self.cache.svg_stats(),
            shadows: self.effects.shadows.stats(),
            layer_blurs: self.effects.layer_blurs.stats(),
            backdrop_blurs: self.effects.backdrop_blurs.stats(),
            subtrees: self.effects.subtrees.stats(),
            text_bitmaps: self.fonts.bitmap_stats(),
        }
    }

    pub fn clear_effect_caches(&mut self) {
        self.effects.clear();
    }

    pub fn render_count(&self) -> u64 {
        self.render_count
    }

    pub fn invalidate(&mut self) {
        self.damage.invalidate();
    }

    pub fn render(
        &mut self,
        scene: &Scene,
        palette: &Palette,
        now: Duration,
        state: &InteractionState,
    ) -> Result<RenderReport, PaintError> {
        self.render_with_resolver(scene, palette, now, state)
    }

    pub fn render_with_resolver(
        &mut self,
        scene: &Scene,
        resolver: &dyn ColorResolver,
        now: Duration,
        state: &InteractionState,
    ) -> Result<RenderReport, PaintError> {
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            self.render_inner(scene, resolver, now, state)
        }));
        match outcome {
            Ok(res) => res,
            Err(payload) => {
                self.damage.invalidate();
                Err(PaintError::RenderPanic(panic_message(payload)))
            }
        }
    }

    pub fn pixmap(&self) -> Option<&Pixmap> {
        self.pixmap.as_ref()
    }

    pub fn premul_rgba(&self) -> Option<&[u8]> {
        self.pixmap.as_ref().map(|p| p.data())
    }

    pub fn dimensions(&self) -> Option<(u32, u32)> {
        self.pixmap.as_ref().map(|p| (p.width(), p.height()))
    }

    pub fn encode_png(&self) -> Result<Vec<u8>, PaintError> {
        let pm = self
            .pixmap
            .as_ref()
            .ok_or_else(|| PaintError::PngEncode("no rendered frame".to_string()))?;
        pm.encode_png()
            .map_err(|e| PaintError::PngEncode(e.to_string()))
    }

    pub fn render_to_png(
        &mut self,
        scene: &Scene,
        palette: &Palette,
        now: Duration,
        state: &InteractionState,
    ) -> Result<Vec<u8>, PaintError> {
        self.render(scene, palette, now, state)?;
        self.encode_png()
    }

    fn render_inner(
        &mut self,
        scene: &Scene,
        resolver: &dyn ColorResolver,
        now: Duration,
        state: &InteractionState,
    ) -> Result<RenderReport, PaintError> {
        let scale = scene.scale.max(0.25);
        let width = (scene.size.width * scale).round() as u32;
        let height = (scene.size.height * scale).round() as u32;
        if width == 0 || height == 0 || width > 16_384 || height > 16_384 {
            return Err(PaintError::InvalidDimensions { width, height });
        }

        let next_deadline = scene.next_deadline(now);
        let size_matches = self
            .pixmap
            .as_ref()
            .is_some_and(|p| p.width() == width && p.height() == height);
        if !size_matches {
            self.damage.invalidate();
        }

        let font_rev = self.fonts.revision();
        let Some(damage) = self
            .damage
            .evaluate(scene, resolver, &self.cache, font_rev, now, state)
        else {
            return Ok(RenderReport {
                changed: false,
                damage: None,
                next_deadline,
                width,
                height,
            });
        };

        let canvas = Rect::new(0.0, 0.0, scene.size.width, scene.size.height);
        let expanded = expand_for_backdrop_blur(&scene.layers, damage.inflate(1.0, 1.0))
            .intersect(canvas)
            .unwrap_or(canvas);
        let px_rect = pixel_rect(expanded, scale, width, height);
        let pw = (px_rect.right() - px_rect.x).round() as u32;
        let ph = (px_rect.bottom() - px_rect.y).round() as u32;
        let use_patch = size_matches
            && self.pixmap.is_some()
            && pw > 0
            && ph > 0
            && (pw < width.saturating_sub(2) || ph < height.saturating_sub(2));

        let mut target = if size_matches && let Some(pm) = self.pixmap.take() {
            pm
        } else {
            Pixmap::new(width, height).ok_or(PaintError::InvalidDimensions { width, height })?
        };
        let bg_color = scene
            .background
            .as_ref()
            .map(|c| c.resolve(resolver))
            .unwrap_or(Color::TRANSPARENT);
        let root_tf = Transform::from_scale(scale, scale);

        if use_patch && let Some(mut patch) = Pixmap::new(pw, ph) {
            patch.fill(bg_color.to_skia());
            let offset = (px_rect.x as i32, px_rect.y as i32);
            let mut ctx = PaintCtx {
                resolver,
                cache: &mut self.cache,
                fonts: &mut self.fonts,
                effects: &mut self.effects,
                entries: self.damage.entries(),
                cursor: 0,
                scene_hash: self.damage.scene_hash(),
                canvas_size: (width, height),
                patch_offset: offset,
                now,
                state,
                scale,
                cull_rect: Some(px_rect),
            };
            for layer in &scene.layers {
                paint_layer(&mut patch, layer, root_tf, None, &mut ctx);
            }
            copy_patch_into(&mut target, &patch, offset.0 as usize, offset.1 as usize);
        } else {
            target.fill(bg_color.to_skia());
            let mut ctx = PaintCtx {
                resolver,
                cache: &mut self.cache,
                fonts: &mut self.fonts,
                effects: &mut self.effects,
                entries: self.damage.entries(),
                cursor: 0,
                scene_hash: self.damage.scene_hash(),
                canvas_size: (width, height),
                patch_offset: (0, 0),
                now,
                state,
                scale,
                cull_rect: None,
            };
            for layer in &scene.layers {
                paint_layer(&mut target, layer, root_tf, None, &mut ctx);
            }
        }

        self.pixmap = Some(target);
        self.render_count = self.render_count.saturating_add(1);
        Ok(RenderReport {
            changed: true,
            damage: Some(expanded),
            next_deadline,
            width,
            height,
        })
    }
}

fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown panic".to_string()
    }
}
