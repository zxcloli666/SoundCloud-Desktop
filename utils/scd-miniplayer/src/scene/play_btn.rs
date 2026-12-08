use scd_native_ui::{UiIcon, WidgetCtx, icon_layer};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, Color, CornerRadii, GradientStop, Layer,
    LayerKind, LayerStyle, LinearGradient, Paint, Palette, Point, Rect, Shadow, StateOverride,
};

use crate::slot_style::{apply_common_slot_style, resolve_color_ref_or};
use crate::slots::{SlotId, SlotStyleOverride};

pub(crate) struct HeroPlaySpec<'a> {
    pub rect: Rect,
    pub radius: f32,
    pub playing: bool,
    pub loading: bool,
    pub disabled: bool,
    pub dimmed_ct: bool,
    pub compact: bool,
    pub light_perf: bool,
    pub a11y_name: &'a str,
    pub style_override: &'a SlotStyleOverride,
}

pub(crate) fn push_hero_play_button(
    ctx: &mut WidgetCtx<'_>,
    pal: &Palette,
    spec: HeroPlaySpec<'_>,
) {
    let tokens = ctx.tokens;
    let ov = spec.style_override;
    let radii = ov.radii.unwrap_or(CornerRadii::uniform(spec.radius));
    let fill = ov.fill.clone().unwrap_or_else(|| {
        if spec.dimmed_ct {
            Paint::Solid(tokens.accent.with_alpha(0.55).into())
        } else {
            Paint::LinearGradient(LinearGradient {
                start: Point::new(0.0, 0.0),
                end: Point::new(0.0, 1.0),
                stops: vec![
                    GradientStop::new(0.0, tokens.accent_hi),
                    GradientStop::new(1.0, tokens.accent),
                ],
            })
        }
    });
    let border = ov.border.clone().or_else(|| {
        let ba = if spec.dimmed_ct {
            0.14
        } else if spec.compact {
            0.20
        } else {
            0.24
        };
        Some(Border::solid(1.0, Color::WHITE.with_alpha(ba)))
    });
    let btn_alpha = if spec.dimmed_ct {
        0.58
    } else if spec.disabled {
        0.45
    } else {
        1.0
    } * ov.opacity.unwrap_or(1.0);
    let mut style = LayerStyle {
        opacity: btn_alpha,
        glows: if spec.light_perf || spec.disabled || spec.dimmed_ct {
            Vec::new()
        } else {
            ov.glows.clone()
        },
        ..LayerStyle::default()
    };
    if !spec.light_perf && !spec.disabled && !spec.dimmed_ct {
        if ov.shadows.is_empty() && !spec.compact {
            style.shadows.push(Shadow::new(
                0.0,
                5.0,
                14.0,
                -2.0,
                tokens.accent.with_alpha(0.48),
            ));
            style.shadows.push(Shadow::new(
                0.0,
                2.0,
                4.0,
                0.0,
                Color::BLACK.with_alpha(0.45),
            ));
        } else {
            style.shadows = ov.shadows.clone();
        }
    }
    let mut a11y = AccessibilityInfo::new(AccessibilityRole::Button, spec.a11y_name);
    a11y.disabled = spec.disabled;

    let id = SlotId::Play.as_str();
    let mut layer = Layer::new(
        id,
        LayerKind::RoundedRect {
            rect: spec.rect,
            radii,
            fill,
            border,
        },
    )
    .with_style(style);
    apply_common_slot_style(&mut layer, ov, spec.light_perf);
    if !spec.disabled {
        layer = layer.with_interactive(a11y);
        layer.hover_style = Some(ov.hover.clone().unwrap_or_else(|| StateOverride {
            scale: Some(1.03),
            ..StateOverride::default()
        }));
        layer.pressed_style = Some(ov.pressed.clone().unwrap_or_else(|| StateOverride {
            scale: Some(0.96),
            ..StateOverride::default()
        }));
    } else {
        layer.accessibility = Some(a11y);
    }
    ctx.scene.layers.push(layer);

    if ov.gloss == Some(true) && !spec.dimmed_ct {
        let inset_x = (spec.rect.width * 0.16).max(5.0);
        let gloss_rect = Rect::new(
            spec.rect.x + inset_x,
            spec.rect.y + 3.0,
            (spec.rect.width - inset_x * 2.0).max(4.0),
            (spec.rect.height * 0.34).clamp(6.0, 12.0),
        );
        ctx.scene.layers.push(Layer::new(
            "play-gloss",
            LayerKind::RoundedRect {
                rect: gloss_rect,
                radii: CornerRadii::uniform(gloss_rect.height * 0.5),
                fill: Paint::LinearGradient(LinearGradient {
                    start: Point::new(0.0, 0.0),
                    end: Point::new(0.0, 1.0),
                    stops: vec![
                        GradientStop::new(0.0, Color::WHITE.with_alpha(0.55 * btn_alpha)),
                        GradientStop::new(1.0, Color::WHITE.with_alpha(0.0)),
                    ],
                }),
                border: None,
            },
        ));
    }

    let base_fg = resolve_color_ref_or(ov.fg.as_ref(), pal, tokens.accent_contrast);
    let fg = base_fg.with_alpha(if spec.dimmed_ct {
        0.60
    } else if spec.disabled {
        0.55
    } else {
        1.0
    });
    let icon_size = if spec.rect.height >= 34.0 { 15.0 } else { 13.0 };
    if spec.loading {
        let ring = Rect::new(
            spec.rect.x + (spec.rect.width - 14.0) * 0.5,
            spec.rect.y + (spec.rect.height - 14.0) * 0.5,
            14.0,
            14.0,
        );
        ctx.scene.layers.push(Layer::new(
            format!("{id}-load"),
            LayerKind::Ellipse {
                rect: ring,
                fill: Paint::None,
                border: Some(Border::solid(2.0, fg.with_alpha(0.75))),
            },
        ));
    } else {
        let icon = if spec.playing {
            UiIcon::Pause
        } else {
            UiIcon::Play
        };
        let nudge_x = if spec.playing { 0.0 } else { 1.0 };
        let ix = spec.rect.x + (spec.rect.width - icon_size) * 0.5 + nudge_x;
        let iy = spec.rect.y + (spec.rect.height - icon_size) * 0.5;
        ctx.scene.layers.push(icon_layer(
            format!("{id}-ic"),
            Rect::new(ix, iy, icon_size, icon_size),
            icon,
            fg,
        ));
    }

    if !spec.disabled {
        ctx.maybe_focus_ring(id, spec.rect, radii.top_left);
    }
}
