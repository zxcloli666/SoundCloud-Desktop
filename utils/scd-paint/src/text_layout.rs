use cosmic_text::{
    Align, Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Style, Weight, Wrap,
};
use tiny_skia::Transform;

use crate::text::{FontFamily, TextAlign, TextLayer, TextOverflow};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct LayoutKey {
    pub text: String,
    pub font: FontFamily,
    pub size_bits: u32,
    pub line_h_bits: u32,
    pub width_bits: u32,
    pub height_bits: u32,
    pub weight: u16,
    pub italic: bool,
    pub letter_spacing_bits: u32,
    pub align: TextAlign,
    pub max_lines: Option<usize>,
    pub overflow: TextOverflow,
    pub font_rev: u64,
}

impl LayoutKey {
    pub(crate) fn new(
        layer: &TextLayer,
        font_size: f32,
        line_height: f32,
        box_w: f32,
        box_h: f32,
        font_rev: u64,
    ) -> Self {
        Self {
            text: layer.text.clone(),
            font: layer.font.clone(),
            size_bits: font_size.to_bits(),
            line_h_bits: line_height.to_bits(),
            width_bits: box_w.to_bits(),
            height_bits: box_h.to_bits(),
            weight: layer.weight.0,
            italic: layer.italic,
            letter_spacing_bits: layer.letter_spacing.to_bits(),
            align: layer.align,
            max_lines: layer.max_lines,
            overflow: layer.overflow,
            font_rev,
        }
    }
}

pub(crate) fn text_transform_scale(tf: Transform) -> f32 {
    let sx = (tf.sx * tf.sx + tf.ky * tf.ky).sqrt();
    let sy = (tf.kx * tf.kx + tf.sy * tf.sy).sqrt();
    ((sx + sy) * 0.5).max(0.25)
}

pub(crate) fn map_text_point(tf: Transform, x: f32, y: f32) -> (f32, f32) {
    let mut pt = tiny_skia::Point::from_xy(x, y);
    tf.map_point(&mut pt);
    (pt.x, pt.y)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn layout_text(
    font_system: &mut FontSystem,
    text: &str,
    metrics: Metrics,
    width: f32,
    height: f32,
    attrs: &Attrs<'_>,
    align: Option<Align>,
    max_lines: Option<usize>,
    overflow: TextOverflow,
) -> Buffer {
    let mut buffer = Buffer::new(font_system, metrics);
    buffer.set_wrap(if max_lines == Some(1) {
        Wrap::None
    } else {
        Wrap::WordOrGlyph
    });
    buffer.set_size(Some(width), Some(height));
    buffer.set_text(text, attrs, Shaping::Advanced, align);
    buffer.shape_until_scroll(font_system, false);

    if overflow != TextOverflow::Ellipsis {
        return buffer;
    }
    let Some(limit) = max_lines else {
        return buffer;
    };
    let overflows = if limit == 1 {
        buffer
            .layout_runs()
            .next()
            .is_some_and(|r| r.line_w > width + 0.5)
    } else {
        buffer.layout_runs().count() > limit
    };
    if !overflows {
        return buffer;
    }

    let chars: Vec<char> = text.chars().collect();
    let (mut lo, mut hi) = (0usize, chars.len());
    let mut best = String::from("\u{2026}");
    while lo <= hi {
        let mid = (lo + hi) / 2;
        let mut candidate: String = chars[..mid].iter().collect();
        while candidate.ends_with(char::is_whitespace) {
            candidate.pop();
        }
        candidate.push('\u{2026}');
        buffer.set_text(&candidate, attrs, Shaping::Advanced, align);
        buffer.shape_until_scroll(font_system, false);
        let fits = if limit == 1 {
            buffer
                .layout_runs()
                .next()
                .is_none_or(|r| r.line_w <= width + 0.5)
        } else {
            buffer.layout_runs().count() <= limit
        };
        if fits {
            best = candidate;
            lo = mid + 1;
        } else if mid == 0 {
            break;
        } else {
            hi = mid - 1;
        }
    }
    buffer.set_text(&best, attrs, Shaping::Advanced, align);
    buffer.shape_until_scroll(font_system, false);
    buffer
}

pub(crate) fn build_attrs(layer: &TextLayer) -> Attrs<'_> {
    let family = match &layer.font {
        FontFamily::SansSerif => Family::SansSerif,
        FontFamily::Serif => Family::Serif,
        FontFamily::Monospace => Family::Monospace,
        FontFamily::Named(name) => Family::Name(name.as_str()),
    };
    let mut attrs = Attrs::new()
        .family(family)
        .weight(Weight(layer.weight.0))
        .style(if layer.italic {
            Style::Italic
        } else {
            Style::Normal
        });
    if layer.letter_spacing.abs() > 1e-4 && layer.size > 0.0 {
        attrs = attrs.letter_spacing(layer.letter_spacing / layer.size);
    }
    attrs
}

pub(crate) fn to_cosmic_align(align: TextAlign) -> Align {
    match align {
        TextAlign::Left => Align::Left,
        TextAlign::Center => Align::Center,
        TextAlign::Right => Align::Right,
    }
}

pub(crate) fn measure_single_line(font_system: &mut FontSystem, layer: &TextLayer) -> f32 {
    if layer.text.is_empty() || layer.size <= 0.0 {
        return 0.0;
    }
    let font_size = layer.size.max(1.0);
    let line_height = layer.line_height.unwrap_or(font_size * 1.25).max(font_size);
    let attrs = build_attrs(layer);
    let metrics = Metrics::new(font_size, line_height);
    let buf = layout_text(
        font_system,
        &layer.text,
        metrics,
        10_000.0,
        line_height * 2.0,
        &attrs,
        None,
        Some(1),
        TextOverflow::Clip,
    );
    buf.layout_runs().next().map(|r| r.line_w).unwrap_or(0.0)
}
