use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Color, CornerRadii, GradientStop, Layer, LayerKind,
    LinearGradient, Paint, Point, Rect, Scene, Shadow,
};

use crate::theme::ThemeTokens;
use crate::widgets::WidgetCtx;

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

pub struct ProgressBarStyle<'a> {
    pub track_id: &'a str,
    pub fill_id: &'a str,
    pub rect: Rect,
    pub ratio: Option<f32>,
    pub track_color: Color,
    pub start_color: Color,
    pub end_color: Color,
    pub glow: Option<Shadow>,
    pub a11y_label: &'a str,
}

pub fn push_progress_bar_styled(scene: &mut Scene, spec: ProgressBarStyle<'_>) {
    let radius = spec.rect.height * 0.5;
    let mut track = Layer::new(
        spec.track_id,
        LayerKind::RoundedRect {
            rect: spec.rect,
            radii: CornerRadii::uniform(radius),
            fill: Paint::Solid(spec.track_color.into()),
            border: None,
        },
    );
    if let Some(r) = spec.ratio {
        let mut info = AccessibilityInfo::new(AccessibilityRole::ProgressBar, spec.a11y_label);
        info.value = Some(format!("{}%", (r.clamp(0.0, 1.0) * 100.0).round() as u32));
        track.accessibility = Some(info);
    }
    scene.layers.push(track);

    let fill_rect = match spec.ratio {
        Some(r) => {
            let clamped = r.clamp(0.0, 1.0);
            if clamped <= 0.001 {
                return;
            }
            let w = (spec.rect.width * clamped).max(spec.rect.height);
            Rect::new(
                spec.rect.x,
                spec.rect.y,
                w.min(spec.rect.width),
                spec.rect.height,
            )
        }
        None => {
            let w = (spec.rect.width * 0.36).max(spec.rect.height);
            Rect::new(
                spec.rect.x + (spec.rect.width - w) * 0.5,
                spec.rect.y,
                w,
                spec.rect.height,
            )
        }
    };

    let fill_paint = if spec.start_color == spec.end_color {
        Paint::Solid(spec.start_color.into())
    } else {
        Paint::LinearGradient(LinearGradient {
            start: Point::new(0.0, 0.5),
            end: Point::new(1.0, 0.5),
            stops: vec![
                GradientStop::new(0.0, spec.start_color),
                GradientStop::new(1.0, spec.end_color),
            ],
        })
    };
    let mut fill = Layer::new(
        spec.fill_id,
        LayerKind::RoundedRect {
            rect: fill_rect,
            radii: CornerRadii::uniform(radius),
            fill: fill_paint,
            border: None,
        },
    );
    if let Some(shadow) = spec.glow {
        fill.style.shadows.push(shadow);
    }
    scene.layers.push(fill);
}

pub fn progress_bar(
    ctx: &mut WidgetCtx<'_>,
    id_prefix: &str,
    rect: Rect,
    ratio: Option<f32>,
    tone: ProgressTone,
) {
    let (start_color, end_color) = tone.colors(ctx.tokens);
    let track_id = format!("{id_prefix}-track");
    let fill_id = format!("{id_prefix}-fill");
    push_progress_bar_styled(
        ctx.scene,
        ProgressBarStyle {
            track_id: &track_id,
            fill_id: &fill_id,
            rect,
            ratio,
            track_color: ctx.tokens.meter_bg,
            start_color,
            end_color,
            glow: None,
            a11y_label: id_prefix,
        },
    );
}
