use tiny_skia::{FillRule, FilterQuality, Mask, Path, Pixmap, PixmapPaint, Transform};

use crate::color::{Color, ImageFit, Paint};
use crate::effects_pixmap::paint_pixmap_shadows;
use crate::geom::{CornerRadii, Rect};
use crate::paint::PaintCtx;
use crate::path::{PathData, build_ellipse_path, build_rect_path, build_rrect_path};
use crate::resolve::ResolvedStyle;
use crate::scene::{Layer, LayerKind};
use crate::skia_paint::{border_to_stroke, build_skia_paint, style_to_stroke};
use crate::style::{Border, StrokeStyle};

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_shape(
    target: &mut Pixmap,
    path: &Path,
    bounds: Rect,
    fill: &Paint,
    border: Option<&Border>,
    resolved: &ResolvedStyle,
    target_tf: Transform,
    clip: Option<&Mask>,
    ctx: &mut PaintCtx<'_>,
) {
    let active_fill = resolved.fill_override.as_ref().unwrap_or(fill);
    let mut owned = None;
    if let Some(p) = build_skia_paint(
        active_fill,
        bounds,
        ctx.resolver,
        ctx.cache,
        ctx.scale,
        &mut owned,
    ) {
        target.fill_path(path, &p, FillRule::Winding, target_tf, clip);
    }
    if let Some(b) = resolved.border_override.as_ref().or(border) {
        let mut owned_b = None;
        if let Some(p) = build_skia_paint(
            &b.paint,
            bounds,
            ctx.resolver,
            ctx.cache,
            ctx.scale,
            &mut owned_b,
        ) {
            let mut stroke = border_to_stroke(b);
            if let Some(w) = resolved.border_width_override {
                stroke.width = w;
            }
            if stroke.width > 0.0 {
                target.stroke_path(path, &p, &stroke, target_tf, clip);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_image(
    target: &mut Pixmap,
    rect: Rect,
    key: &str,
    fit: ImageFit,
    radii: CornerRadii,
    target_tf: Transform,
    clip: Option<&Mask>,
    ctx: &mut PaintCtx<'_>,
) {
    let w = (rect.width * ctx.scale).round().max(1.0) as u32;
    let h = (rect.height * ctx.scale).round().max(1.0) as u32;
    let radii_px = CornerRadii {
        top_left: radii.top_left * ctx.scale,
        top_right: radii.top_right * ctx.scale,
        bottom_right: radii.bottom_right * ctx.scale,
        bottom_left: radii.bottom_left * ctx.scale,
    };
    let Some(pm) = ctx.cache.get_image_pixmap_rounded(key, w, h, fit, radii_px) else {
        return;
    };
    let draw_tf = target_tf
        .pre_translate(rect.x, rect.y)
        .pre_scale(rect.width / w as f32, rect.height / h as f32);
    if is_integer_unit_translate(draw_tf) {
        crate::blit::blit_premul(
            target,
            pm.as_ref(),
            draw_tf.tx.round() as i32,
            draw_tf.ty.round() as i32,
            1.0,
            clip,
        );
        return;
    }
    let pm_paint = PixmapPaint {
        quality: FilterQuality::Bilinear,
        ..PixmapPaint::default()
    };
    target.draw_pixmap(0, 0, pm.as_ref().as_ref(), &pm_paint, draw_tf, clip);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_svg(
    target: &mut Pixmap,
    layer: &Layer,
    resolved: &ResolvedStyle,
    rect: Rect,
    key: &str,
    fit: ImageFit,
    tint: Option<Color>,
    world_tf: Transform,
    target_tf: Transform,
    clip: Option<&Mask>,
    ctx: &mut PaintCtx<'_>,
) {
    let w = (rect.width * ctx.scale).round().max(1.0) as u32;
    let h = (rect.height * ctx.scale).round().max(1.0) as u32;
    let svg_rev = ctx.cache.key_revision(key);
    let Some(pm) = ctx.cache.get_svg_pixmap(key, w, h, fit, tint) else {
        return;
    };
    let world_draw_tf = world_tf
        .pre_translate(rect.x, rect.y)
        .pre_scale(rect.width / w as f32, rect.height / h as f32);
    if !layer.style.shadows.is_empty() || !resolved.glows.is_empty() {
        paint_pixmap_shadows(
            target,
            pm.as_ref(),
            key,
            svg_rev,
            fit,
            tint,
            world_draw_tf,
            &layer.style.shadows,
            &resolved.glows,
            ctx.resolver,
            ctx.scale,
            ctx.patch_offset,
            clip,
            ctx.effects,
        );
    }
    let draw_tf = target_tf
        .pre_translate(rect.x, rect.y)
        .pre_scale(rect.width / w as f32, rect.height / h as f32);
    if is_integer_unit_translate(draw_tf) {
        crate::blit::blit_premul(
            target,
            pm.as_ref(),
            draw_tf.tx.round() as i32,
            draw_tf.ty.round() as i32,
            1.0,
            clip,
        );
        return;
    }
    let pm_paint = PixmapPaint {
        quality: FilterQuality::Bilinear,
        ..PixmapPaint::default()
    };
    target.draw_pixmap(0, 0, pm.as_ref().as_ref(), &pm_paint, draw_tf, clip);
}

fn is_integer_unit_translate(tf: Transform) -> bool {
    (tf.sx - 1.0).abs() < 1e-3
        && (tf.sy - 1.0).abs() < 1e-3
        && tf.kx.abs() < 1e-4
        && tf.ky.abs() < 1e-4
        && (tf.tx - tf.tx.round()).abs() < 0.02
        && (tf.ty - tf.ty.round()).abs() < 0.02
}

pub(crate) fn intersect_mask(
    target: &Pixmap,
    path: &Path,
    target_tf: Transform,
    outer: Option<&Mask>,
) -> Option<Mask> {
    let mut mask = Mask::new(target.width(), target.height())?;
    mask.fill_path(path, FillRule::Winding, true, target_tf);
    if let Some(prev) = outer {
        for (a, b) in mask.data_mut().iter_mut().zip(prev.data().iter()) {
            *a = ((u16::from(*a) * u16::from(*b) + 127) / 255) as u8;
        }
    }
    Some(mask)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_path_layer(
    target: &mut Pixmap,
    path: &PathData,
    fill: &Paint,
    stroke: Option<&StrokeStyle>,
    resolved: &ResolvedStyle,
    target_tf: Transform,
    clip: Option<&Mask>,
    ctx: &mut PaintCtx<'_>,
) {
    let Some(sk_path) = path.to_skia_path() else {
        return;
    };
    let bounds = path.bounds();
    let active_fill = resolved.fill_override.as_ref().unwrap_or(fill);
    let mut owned = None;
    if let Some(p) = build_skia_paint(
        active_fill,
        bounds,
        ctx.resolver,
        ctx.cache,
        ctx.scale,
        &mut owned,
    ) {
        target.fill_path(&sk_path, &p, FillRule::Winding, target_tf, clip);
    }
    if let Some(st) = stroke {
        let mut owned_st = None;
        if let Some(p) = build_skia_paint(
            &st.paint,
            bounds,
            ctx.resolver,
            ctx.cache,
            ctx.scale,
            &mut owned_st,
        ) {
            target.stroke_path(&sk_path, &p, &style_to_stroke(st), target_tf, clip);
        }
    }
}

pub(crate) fn is_cacheable_static_layer(layer: &Layer) -> bool {
    match &layer.kind {
        LayerKind::Group { children, .. } => !children.is_empty(),
        LayerKind::Rect { fill, border, .. }
        | LayerKind::RoundedRect { fill, border, .. }
        | LayerKind::Ellipse { fill, border, .. } => {
            !matches!(fill, Paint::Solid(_) | Paint::None) || border.is_some()
        }
        LayerKind::Path { .. } => true,
        _ => false,
    }
}

pub(crate) fn layer_shape_path(layer: &Layer) -> Option<Path> {
    match &layer.kind {
        LayerKind::Rect { rect, .. } => build_rect_path(*rect),
        LayerKind::RoundedRect { rect, radii, .. } => build_rrect_path(*rect, *radii),
        LayerKind::Ellipse { rect, .. } => build_ellipse_path(*rect),
        LayerKind::Path { path, .. } => path.to_skia_path(),
        LayerKind::Image { rect, radii, .. } => build_rrect_path(*rect, *radii),
        LayerKind::Svg { rect, .. } | LayerKind::Text(crate::text::TextLayer { rect, .. }) => {
            build_rect_path(*rect)
        }
        LayerKind::Group {
            bounds: Some(rect), ..
        } => build_rect_path(*rect),
        LayerKind::Group { bounds: None, .. } => build_rect_path(layer.local_bounds()),
    }
}
