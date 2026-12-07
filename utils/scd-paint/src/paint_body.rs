use tiny_skia::{Mask, Pixmap, Transform};

use crate::paint::{PaintCtx, paint_layer};
use crate::paint_ops::{paint_image, paint_path_layer, paint_shape, paint_svg};
use crate::path::{build_ellipse_path, build_rect_path, build_rrect_path};
use crate::resolve::ResolvedStyle;
use crate::scene::{Layer, LayerKind};

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_body(
    target: &mut Pixmap,
    layer: &Layer,
    resolved: &ResolvedStyle,
    world_tf: Transform,
    target_tf: Transform,
    clip: Option<&Mask>,
    ctx: &mut PaintCtx<'_>,
) {
    match &layer.kind {
        LayerKind::Rect { rect, fill, border } => {
            if let Some(p) = build_rect_path(*rect) {
                paint_shape(
                    target,
                    &p,
                    *rect,
                    fill,
                    border.as_ref(),
                    resolved,
                    target_tf,
                    clip,
                    ctx,
                );
            }
        }
        LayerKind::RoundedRect {
            rect,
            radii,
            fill,
            border,
        } => {
            if let Some(p) = build_rrect_path(*rect, *radii) {
                paint_shape(
                    target,
                    &p,
                    *rect,
                    fill,
                    border.as_ref(),
                    resolved,
                    target_tf,
                    clip,
                    ctx,
                );
            }
        }
        LayerKind::Ellipse { rect, fill, border } => {
            if let Some(p) = build_ellipse_path(*rect) {
                paint_shape(
                    target,
                    &p,
                    *rect,
                    fill,
                    border.as_ref(),
                    resolved,
                    target_tf,
                    clip,
                    ctx,
                );
            }
        }
        LayerKind::Path { path, fill, stroke } => {
            paint_path_layer(
                target,
                path,
                fill,
                stroke.as_ref(),
                resolved,
                target_tf,
                clip,
                ctx,
            );
        }
        LayerKind::Text(text) => {
            let color = resolved
                .text_color_override
                .as_ref()
                .unwrap_or(&text.color)
                .resolve(ctx.resolver);
            ctx.fonts.draw_text(target, text, color, target_tf, clip);
        }
        LayerKind::Image {
            rect,
            key,
            fit,
            radii,
        } => paint_image(target, *rect, key, *fit, *radii, target_tf, clip, ctx),
        LayerKind::Svg {
            rect,
            key,
            tint,
            fit,
        } => {
            let tint_color = resolved
                .svg_tint_override
                .as_ref()
                .or(tint.as_ref())
                .map(|c| c.resolve(ctx.resolver));
            paint_svg(
                target, layer, resolved, *rect, key, *fit, tint_color, world_tf, target_tf, clip,
                ctx,
            );
        }
        LayerKind::Group { children, .. } => {
            for child in children {
                paint_layer(target, child, world_tf, clip, ctx);
            }
        }
    }
}
