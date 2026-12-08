use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Color, CornerRadii, GradientStop, Layer, LayerKind,
    LinearGradient, Paint, Point, Rect, StateOverride, TextAlign,
};

use crate::icons::UiIcon;
use crate::theme::ThemeTokens;
use crate::widgets::{
    PillButtonSpec, WidgetCtx, XsButtonSpec, icon_layer, pill_button, text_layer, xs_icon_button,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressTone {
    Info,
    Star,
    Accent,
    Ok,
    Warn,
    Bad,
}

impl ProgressTone {
    pub fn colors(self, tokens: &ThemeTokens) -> (Color, Color) {
        match self {
            Self::Info => (tokens.info, tokens.info_hi),
            Self::Star => (tokens.star_from, tokens.star_to),
            Self::Accent => (tokens.accent_seek_start, tokens.accent),
            Self::Ok => (tokens.ok, tokens.ok),
            Self::Warn => (tokens.warn, tokens.warn),
            Self::Bad => (tokens.bad, tokens.bad),
        }
    }
}

pub enum MetricAction<'a> {
    Close {
        id: &'a str,
        a11y_name: &'a str,
    },
    Retry {
        id: &'a str,
        label: &'a str,
        a11y_name: &'a str,
    },
}

pub struct MetricRowSpec<'a> {
    pub id: &'a str,
    pub rect: Rect,
    pub icon: UiIcon,
    pub icon_tint: Option<Color>,
    pub title: &'a str,
    pub value: Option<&'a str>,
    pub value_tint: Option<Color>,
    pub progress: Option<Option<f32>>,
    pub tone: ProgressTone,
    pub clickable: bool,
    pub a11y_name: &'a str,
    pub action: Option<MetricAction<'a>>,
}

pub fn progress_bar(
    ctx: &mut WidgetCtx<'_>,
    id_prefix: &str,
    rect: Rect,
    ratio: Option<f32>,
    tone: ProgressTone,
) {
    let radius = rect.height * 0.5;
    let mut track = Layer::new(
        format!("{id_prefix}-track"),
        LayerKind::RoundedRect {
            rect,
            radii: CornerRadii::uniform(radius),
            fill: Paint::Solid(ctx.tokens.meter_bg.into()),
            border: None,
        },
    );
    if let Some(r) = ratio {
        let mut info = AccessibilityInfo::new(AccessibilityRole::ProgressBar, id_prefix);
        info.value = Some(format!("{}%", (r.clamp(0.0, 1.0) * 100.0).round() as u32));
        track.accessibility = Some(info);
    }
    ctx.scene.layers.push(track);

    let (start_c, end_c) = tone.colors(ctx.tokens);
    let fill_rect = match ratio {
        Some(r) => {
            let clamped = r.clamp(0.0, 1.0);
            if clamped <= 0.001 {
                return;
            }
            let w = (rect.width * clamped).max(rect.height);
            Rect::new(rect.x, rect.y, w.min(rect.width), rect.height)
        }
        None => {
            let w = (rect.width * 0.36).max(rect.height);
            Rect::new(rect.x + (rect.width - w) * 0.5, rect.y, w, rect.height)
        }
    };

    let fill_paint = if start_c == end_c {
        Paint::Solid(start_c.into())
    } else {
        Paint::LinearGradient(LinearGradient {
            start: Point::new(0.0, 0.5),
            end: Point::new(1.0, 0.5),
            stops: vec![
                GradientStop::new(0.0, start_c),
                GradientStop::new(1.0, end_c),
            ],
        })
    };
    ctx.scene.layers.push(Layer::new(
        format!("{id_prefix}-fill"),
        LayerKind::RoundedRect {
            rect: fill_rect,
            radii: CornerRadii::uniform(radius),
            fill: fill_paint,
            border: None,
        },
    ));
}

pub fn metric_row(ctx: &mut WidgetCtx<'_>, spec: MetricRowSpec<'_>) {
    let tokens = ctx.tokens;
    let radius = 8.0;
    if spec.clickable {
        let mut bg = Layer::new(
            spec.id,
            LayerKind::RoundedRect {
                rect: spec.rect,
                radii: CornerRadii::uniform(radius),
                fill: Paint::None,
                border: None,
            },
        )
        .with_interactive(AccessibilityInfo::new(
            AccessibilityRole::MenuItem,
            spec.a11y_name,
        ));
        bg.hover_style = Some(StateOverride {
            fill: Some(Paint::Solid(tokens.row_hover.into())),
            ..StateOverride::default()
        });
        bg.pressed_style = Some(StateOverride {
            fill: Some(Paint::Solid(tokens.row_pressed.into())),
            ..StateOverride::default()
        });
        ctx.scene.layers.push(bg);
    }

    let head_y = spec.rect.y + 5.0;
    let head_h = 18.0;
    let pad_x = 8.0;
    let left_x = spec.rect.x + pad_x;
    let ic_y = head_y + (head_h - 13.0) * 0.5;
    ctx.scene.layers.push(icon_layer(
        format!("{}-ic", spec.id),
        Rect::new(left_x, ic_y, 13.0, 13.0),
        spec.icon,
        spec.icon_tint.unwrap_or(tokens.muted),
    ));
    let title_x = left_x + 20.0;

    let mut right_edge = spec.rect.x + spec.rect.width - pad_x;
    let action_rect = match &spec.action {
        Some(MetricAction::Close { .. }) => {
            let bx = right_edge - 18.0;
            right_edge = bx - 6.0;
            Some(Rect::new(bx, head_y, 18.0, 18.0))
        }
        Some(MetricAction::Retry { label, .. }) => {
            let w = (label.chars().count() as f32 * 6.8 + 16.0).clamp(48.0, 88.0);
            let bx = right_edge - w;
            right_edge = bx - 6.0;
            Some(Rect::new(bx, head_y - 1.0, w, 20.0))
        }
        None => None,
    };

    if let Some(val) = spec.value {
        let val_w = (val.chars().count() as f32 * 6.8 + 4.0).clamp(24.0, 96.0);
        let val_x = (right_edge - val_w).max(title_x + 40.0);
        ctx.scene.layers.push(text_layer(
            format!("{}-val", spec.id),
            val,
            Rect::new(val_x, head_y, right_edge - val_x, head_h),
            11.5,
            tokens.weights.medium,
            spec.value_tint.unwrap_or(tokens.muted),
            TextAlign::Right,
            tokens,
        ));
        right_edge = val_x - 6.0;
    }

    let title_w = (right_edge - title_x).max(20.0);
    ctx.scene.layers.push(text_layer(
        format!("{}-title", spec.id),
        spec.title,
        Rect::new(title_x, head_y, title_w, head_h),
        12.5,
        tokens.weights.medium,
        tokens.text,
        TextAlign::Left,
        tokens,
    ));

    if let Some(ratio_opt) = spec.progress {
        let bar_y = head_y + head_h + 6.0;
        let bar_rect = Rect::new(left_x, bar_y, spec.rect.width - pad_x * 2.0, 4.0);
        progress_bar(
            ctx,
            &format!("{}-bar", spec.id),
            bar_rect,
            ratio_opt,
            spec.tone,
        );
    }

    if spec.clickable {
        ctx.maybe_focus_ring(spec.id, spec.rect, radius);
    }

    match (spec.action, action_rect) {
        (Some(MetricAction::Close { id, a11y_name }), Some(rect)) => {
            xs_icon_button(
                ctx,
                XsButtonSpec {
                    id,
                    rect,
                    icon: UiIcon::Close,
                    a11y_name,
                    tint_override: None,
                },
            );
        }
        (
            Some(MetricAction::Retry {
                id,
                label,
                a11y_name,
            }),
            Some(rect),
        ) => {
            pill_button(
                ctx,
                PillButtonSpec {
                    id,
                    rect,
                    label,
                    a11y_name,
                    bg: None,
                    fg: None,
                    border: None,
                    font_size: 11.0,
                },
            );
        }
        _ => {}
    }
}
