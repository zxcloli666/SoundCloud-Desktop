use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, Color, CornerRadii, FontFamily, FontWeight,
    GradientStop, Layer, LayerId, LayerKind, LayerStyle, LinearGradient, Paint, Point, Rect, Scene,
    Shadow, StateOverride, TextAlign,
};

use crate::dialog::text::{maybe_focus, svg_icon, text_line, text_sans};
use crate::dialog::theme::{
    ACCENT, ACCENT_HI, DANGER, DANGER_HI, GHOST_BG, GHOST_BG_SOFT, GHOST_BORDER, GHOST_HOVER,
    GHOST_HOVER_SOFT, GHOST_PRESSED, GHOST_PRESSED_SOFT, TEXT_BODY_SOFT, TEXT_MID, TEXT_QUIET,
    estimate_sans_width,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonTone {
    Ghost,
    GhostSoft,
    GhostDim,
    Primary,
    PrimarySoft,
    Danger,
}

pub struct DialogButtonSpec<'a> {
    pub id: &'a str,
    pub rect: Rect,
    pub radius: f32,
    pub label: &'a str,
    pub icon_key: Option<&'a str>,
    pub tone: ButtonTone,
}

pub fn push_button(
    scene: &mut Scene,
    spec: DialogButtonSpec<'_>,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    let disabled = spec.tone == ButtonTone::GhostDim;
    let (fill, border, fg, shadow, hover_fill, pressed_fill) = button_palette(spec.tone);
    let mut a11y = AccessibilityInfo::new(AccessibilityRole::Button, spec.label);
    a11y.disabled = disabled;
    let mut style = LayerStyle::default();
    if disabled {
        style.opacity = 0.42;
    }
    if let Some(sh) = shadow {
        style.shadows.push(sh);
    }

    let mut btn = Layer::new(
        spec.id,
        LayerKind::RoundedRect {
            rect: spec.rect,
            radii: CornerRadii::uniform(spec.radius),
            fill,
            border: Some(border),
        },
    )
    .with_style(style);
    if !disabled {
        btn = btn.with_interactive(a11y);
        if let Some(hf) = hover_fill {
            btn.hover_style = Some(StateOverride {
                fill: Some(hf),
                ..StateOverride::default()
            });
        }
        btn.pressed_style = Some(StateOverride {
            fill: pressed_fill,
            scale: Some(0.98),
            ..StateOverride::default()
        });
    } else {
        btn.accessibility = Some(a11y);
    }
    scene.layers.push(btn);

    let text_style = LayerStyle {
        opacity: if disabled { 0.42 } else { 1.0 },
        ..LayerStyle::default()
    };
    if let Some(icon_key) = spec.icon_key {
        let label_est = estimate_sans_width(spec.label, 12.5).min(spec.rect.width - 30.0);
        let content_w = 13.0 + 6.0 + label_est;
        let start_x = spec.rect.x + ((spec.rect.width - content_w) * 0.5).max(10.0);
        let ic_y = spec.rect.y + (spec.rect.height - 13.0) * 0.5;
        scene.layers.push(
            svg_icon(
                format!("{}-ic", spec.id),
                Rect::new(start_x, ic_y, 13.0, 13.0),
                icon_key,
                fg,
            )
            .with_style(text_style.clone()),
        );
        scene.layers.push(
            text_sans(
                format!("{}-lbl", spec.id),
                spec.label,
                Rect::new(
                    start_x + 19.0,
                    spec.rect.y,
                    (spec.rect.right() - (start_x + 24.0)).max(24.0),
                    spec.rect.height,
                ),
                12.5,
                FontWeight::SEMIBOLD,
                fg,
                TextAlign::Left,
            )
            .with_style(text_style),
        );
    } else {
        scene.layers.push(
            text_sans(
                format!("{}-lbl", spec.id),
                spec.label,
                spec.rect,
                12.5,
                FontWeight::SEMIBOLD,
                fg,
                TextAlign::Center,
            )
            .with_style(text_style),
        );
    }
    if !disabled {
        maybe_focus(scene, spec.id, spec.rect, spec.radius, focused, show_focus);
    }
}

pub fn push_quiet_button(
    scene: &mut Scene,
    id: &str,
    rect: Rect,
    label: &str,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    let mut btn = Layer::new(
        id,
        LayerKind::RoundedRect {
            rect,
            radii: CornerRadii::uniform(7.0),
            fill: Paint::None,
            border: None,
        },
    )
    .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, label));
    btn.hover_style = Some(StateOverride {
        fill: Some(Paint::Solid(Color::rgba(255, 255, 255, 16).into())),
        ..StateOverride::default()
    });
    scene.layers.push(btn);
    scene.layers.push(text_line(
        format!("{id}-lbl"),
        label,
        Rect::new(
            rect.x + 8.0,
            rect.y,
            (rect.width - 16.0).max(20.0),
            rect.height,
        ),
        12.0,
        FontWeight::MEDIUM,
        TEXT_QUIET,
        FontFamily::SansSerif,
        TextAlign::Left,
    ));
    maybe_focus(scene, id, rect, 7.0, focused, show_focus);
}

#[allow(clippy::type_complexity)]
fn button_palette(
    tone: ButtonTone,
) -> (
    Paint,
    Border,
    Color,
    Option<Shadow>,
    Option<Paint>,
    Option<Paint>,
) {
    match tone {
        ButtonTone::Ghost => (
            Paint::Solid(GHOST_BG.into()),
            Border::solid(1.0, GHOST_BORDER),
            TEXT_MID,
            None,
            Some(Paint::Solid(GHOST_HOVER.into())),
            Some(Paint::Solid(GHOST_PRESSED.into())),
        ),
        ButtonTone::GhostSoft => (
            Paint::Solid(GHOST_BG_SOFT.into()),
            Border::solid(1.0, GHOST_BORDER),
            TEXT_BODY_SOFT,
            None,
            Some(Paint::Solid(GHOST_HOVER_SOFT.into())),
            Some(Paint::Solid(GHOST_PRESSED_SOFT.into())),
        ),
        ButtonTone::GhostDim => (
            Paint::Solid(GHOST_BG.into()),
            Border::solid(1.0, GHOST_BORDER),
            TEXT_MID,
            None,
            None,
            None,
        ),
        ButtonTone::Primary => (
            Paint::LinearGradient(LinearGradient {
                start: Point::new(0.5, 0.0),
                end: Point::new(0.5, 1.0),
                stops: vec![
                    GradientStop::new(0.0, ACCENT_HI),
                    GradientStop::new(1.0, ACCENT),
                ],
            }),
            Border::solid(1.0, Color::rgba(255, 255, 255, 56)),
            Color::WHITE,
            Some(Shadow::new(
                0.0,
                6.0,
                18.0,
                -4.0,
                Color::rgba(255, 85, 0, 133),
            )),
            Some(Paint::Solid(ACCENT_HI.into())),
            None,
        ),
        ButtonTone::PrimarySoft => (
            Paint::LinearGradient(LinearGradient {
                start: Point::new(0.5, 0.0),
                end: Point::new(0.5, 1.0),
                stops: vec![
                    GradientStop::new(0.0, ACCENT_HI),
                    GradientStop::new(1.0, ACCENT),
                ],
            }),
            Border::solid(1.0, Color::rgba(255, 255, 255, 61)),
            Color::WHITE,
            Some(Shadow::new(
                0.0,
                6.0,
                18.0,
                -4.0,
                Color::rgba(255, 85, 0, 138),
            )),
            Some(Paint::Solid(ACCENT_HI.into())),
            None,
        ),
        ButtonTone::Danger => (
            Paint::LinearGradient(LinearGradient {
                start: Point::new(0.5, 0.0),
                end: Point::new(0.5, 1.0),
                stops: vec![
                    GradientStop::new(0.0, DANGER_HI),
                    GradientStop::new(1.0, DANGER),
                ],
            }),
            Border::solid(1.0, Color::rgba(255, 255, 255, 51)),
            Color::WHITE,
            Some(Shadow::new(
                0.0,
                6.0,
                18.0,
                -4.0,
                Color::rgba(220, 38, 38, 133),
            )),
            Some(Paint::Solid(DANGER_HI.into())),
            None,
        ),
    }
}
