use scd_paint::{
    Color, FontFamily, FontWeight, ImageFit, Layer, LayerId, LayerKind, Rect, Scene, Shadow,
    TextAlign, TextLayer, TextOverflow,
};

use crate::dialog::theme::{ACCENT, ACCENT_BAR_END, BAD, DANGER, FOCUS_RING};
use crate::focus::push_focus_ring_color;
use crate::widgets::{ProgressBarStyle, push_progress_bar_styled};

pub fn push_progress_bar(
    scene: &mut Scene,
    id: &str,
    rect: Rect,
    a11y_label: &str,
    percent: u8,
    danger: bool,
) {
    let pct = percent.min(100);
    let (start_color, end_color, glow_c) = if danger {
        (DANGER, BAD, Color::rgba(220, 38, 38, 140))
    } else {
        (ACCENT, ACCENT_BAR_END, Color::rgba(255, 85, 0, 145))
    };
    let track_id = format!("{id}-rail");
    let fill_id = format!("{id}-fill");
    push_progress_bar_styled(
        scene,
        ProgressBarStyle {
            track_id: &track_id,
            fill_id: &fill_id,
            rect,
            ratio: Some(f32::from(pct) / 100.0),
            track_color: Color::rgba(255, 255, 255, 31),
            start_color,
            end_color,
            glow: Some(Shadow::new(0.0, 0.0, 10.0, 0.0, glow_c)),
            a11y_label,
        },
    );
}

pub fn svg_icon(id: impl Into<LayerId>, rect: Rect, key: &str, tint: Color) -> Layer {
    Layer::new(
        id,
        LayerKind::Svg {
            rect,
            key: key.to_owned(),
            tint: Some(tint.into()),
            fit: ImageFit::Contain,
        },
    )
}

#[allow(clippy::too_many_arguments)]
pub fn text_line(
    id: impl Into<LayerId>,
    text: impl Into<String>,
    rect: Rect,
    size: f32,
    weight: FontWeight,
    color: Color,
    font: FontFamily,
    align: TextAlign,
) -> Layer {
    let mut t = TextLayer::new(text, rect, size, color);
    t.font = font;
    t.weight = weight;
    t.align = align;
    t.line_height = Some(rect.height.max(size));
    t.max_lines = Some(1);
    t.overflow = TextOverflow::Ellipsis;
    Layer::new(id, LayerKind::Text(t))
}

pub fn text_sans(
    id: impl Into<LayerId>,
    text: impl Into<String>,
    rect: Rect,
    size: f32,
    weight: FontWeight,
    color: Color,
    align: TextAlign,
) -> Layer {
    text_line(
        id,
        text,
        rect,
        size,
        weight,
        color,
        FontFamily::SansSerif,
        align,
    )
}

pub fn text_mono(
    id: impl Into<LayerId>,
    text: impl Into<String>,
    rect: Rect,
    size: f32,
    weight: FontWeight,
    color: Color,
    align: TextAlign,
) -> Layer {
    text_line(
        id,
        text,
        rect,
        size,
        weight,
        color,
        FontFamily::Monospace,
        align,
    )
}

pub fn text_sans_multi(
    id: impl Into<LayerId>,
    text: impl Into<String>,
    rect: Rect,
    size: f32,
    weight: FontWeight,
    color: Color,
    max_lines: usize,
) -> Layer {
    let mut t = TextLayer::multiline(text, rect, size, color, max_lines);
    t.font = FontFamily::SansSerif;
    t.weight = weight;
    t.line_height = Some(size * 1.38);
    Layer::new(id, LayerKind::Text(t))
}

pub fn maybe_focus(
    scene: &mut Scene,
    id: &str,
    rect: Rect,
    radius: f32,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    if show_focus && focused.is_some_and(|f| f.as_str() == id) {
        push_focus_ring_color(scene, format!("{id}-focus"), rect, radius, 1.5, FOCUS_RING);
    }
}
