use scd_paint::{
    AccessibilityInfo, AccessibilityRole, CornerRadii, GradientStop, Layer, LayerKind,
    LinearGradient, Paint, Point, Rect, TextAlign,
};

use crate::widgets::{WidgetCtx, text_layer};

pub struct SeekBarSpec<'a> {
    pub id_prefix: &'a str,
    pub rail_rect: Rect,
    pub times_y: f32,
    pub ratio: f32,
    pub elapsed_text: &'a str,
    pub duration_text: &'a str,
    pub scale_factor: f32,
    pub disabled: bool,
    pub a11y_label: &'a str,
}

pub fn seek_bar(ctx: &mut WidgetCtx<'_>, spec: SeekBarSpec<'_>) {
    let tokens = ctx.tokens;
    let rail = spec.rail_rect;
    let hit_id = format!("{}-hit", spec.id_prefix);
    let hit_rect = Rect::new(rail.x, rail.y - 6.0, rail.width, rail.height + 12.0);
    let mut a11y = AccessibilityInfo::new(AccessibilityRole::Slider, spec.a11y_label);
    a11y.value = Some(format!("{} / {}", spec.elapsed_text, spec.duration_text));
    a11y.disabled = spec.disabled;
    let mut hit = Layer::new(
        hit_id.clone(),
        LayerKind::Rect {
            rect: hit_rect,
            fill: Paint::None,
            border: None,
        },
    );
    if !spec.disabled {
        hit = hit.with_interactive(a11y);
    } else {
        hit.accessibility = Some(a11y);
    }
    ctx.scene.layers.push(hit);

    let radius = rail.height * 0.5;
    ctx.scene.layers.push(Layer::new(
        format!("{}-rail", spec.id_prefix),
        LayerKind::RoundedRect {
            rect: rail,
            radii: CornerRadii::uniform(radius),
            fill: Paint::Solid(tokens.track_bg.into()),
            border: None,
        },
    ));

    let scale = spec.scale_factor.max(1.0);
    let clamped = spec.ratio.clamp(0.0, 1.0);
    let quantized_w = ((rail.width * clamped) * scale).round() / scale;
    if quantized_w > 0.0 {
        let fill_w = quantized_w.max(rail.height).min(rail.width);
        ctx.scene.layers.push(Layer::new(
            format!("{}-fill", spec.id_prefix),
            LayerKind::RoundedRect {
                rect: Rect::new(rail.x, rail.y, fill_w, rail.height),
                radii: CornerRadii::uniform(radius),
                fill: Paint::LinearGradient(LinearGradient {
                    start: Point::new(0.0, 0.5),
                    end: Point::new(1.0, 0.5),
                    stops: vec![
                        GradientStop::new(0.0, tokens.accent_seek_start),
                        GradientStop::new(1.0, tokens.accent),
                    ],
                }),
                border: None,
            },
        ));
    }

    let half_w = rail.width * 0.5;
    let time_h = 13.0;
    let weight = if tokens.is_dark {
        tokens.weights.body
    } else {
        tokens.weights.bold
    };
    ctx.scene.layers.push(text_layer(
        format!("{}-cur", spec.id_prefix),
        spec.elapsed_text,
        Rect::new(rail.x, spec.times_y, half_w, time_h),
        10.5,
        weight,
        tokens.muted,
        TextAlign::Left,
        tokens,
    ));
    ctx.scene.layers.push(text_layer(
        format!("{}-dur", spec.id_prefix),
        spec.duration_text,
        Rect::new(rail.x + half_w, spec.times_y, half_w, time_h),
        10.5,
        weight,
        tokens.muted,
        TextAlign::Right,
        tokens,
    ));

    if !spec.disabled {
        ctx.maybe_focus_ring(&hit_id, hit_rect, 4.0);
    }
}

pub fn seek_ratio_from_x(rail_rect: Rect, x: f32) -> f32 {
    if rail_rect.width <= 0.0 {
        return 0.0;
    }
    ((x - rail_rect.x) / rail_rect.width).clamp(0.0, 1.0)
}
