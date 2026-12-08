use scd_paint::{
    Animation, Border, ClipShape, Color, ColorRef, CornerRadii, Glow, Paint, PathData, Rect,
    Shadow, StateOverride,
};
use scd_themes::mini_player::WindowMaterialSpec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SlotStyleOverride {
    pub radii: Option<CornerRadii>,
    pub fill: Option<Paint>,
    pub border: Option<Border>,
    pub fg: Option<ColorRef>,
    pub accent: Option<ColorRef>,
    pub secondary_fg: Option<ColorRef>,
    pub bar_fill: Option<Paint>,
    pub track_fill: Option<Paint>,
    pub opacity: Option<f32>,
    pub blur: Option<f32>,
    pub backdrop_blur: Option<f32>,
    pub rotate: Option<f32>,
    pub clip: Option<ClipShape>,
    pub font_size: Option<f32>,
    pub font_weight: Option<u16>,
    pub letter_spacing: Option<f32>,
    pub shadows: Vec<Shadow>,
    pub glows: Vec<Glow>,
    pub hover: Option<StateOverride>,
    pub hover_fg: Option<ColorRef>,
    pub pressed: Option<StateOverride>,
    pub pressed_fg: Option<ColorRef>,
    pub active_fill: Option<Paint>,
    pub active_border: Option<Border>,
    pub active_fg: Option<ColorRef>,
    pub gloss: Option<bool>,
    pub animations: Vec<Animation>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowChrome {
    pub chassis_rect: Rect,
    pub bleed: [f32; 4],
    pub chassis_radii: CornerRadii,
    pub chassis_path: Option<PathData>,
    pub chassis_fill: Option<Paint>,
    pub chassis_border: Option<Border>,
    pub chassis_shadows: Vec<Shadow>,
    pub chassis_glows: Vec<Glow>,
    pub show_aura: bool,
    pub show_default_rim: bool,
    pub show_top_sheen: bool,
    pub show_divider: bool,
    pub material: Option<WindowMaterialSpec>,
}

impl WindowChrome {
    pub fn default_for(width: f32, height: f32, radius: f32) -> Self {
        Self {
            chassis_rect: Rect::new(0.0, 0.0, width, height),
            bleed: [0.0; 4],
            chassis_radii: CornerRadii::uniform(radius),
            chassis_path: None,
            chassis_fill: None,
            chassis_border: None,
            chassis_shadows: Vec::new(),
            chassis_glows: Vec::new(),
            show_aura: true,
            show_default_rim: true,
            show_top_sheen: true,
            show_divider: true,
            material: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeWindowMetrics {
    pub width: f64,
    pub height: f64,
    pub corner_radius: f64,
    pub bleed: [f64; 4],
    pub material: Option<WindowMaterialSpec>,
}

pub(crate) fn resolve_color_ref_or(
    cr: Option<&ColorRef>,
    pal: &scd_paint::Palette,
    fallback: Color,
) -> Color {
    cr.map_or(fallback, |c| c.resolve(pal))
}

pub(crate) fn sample_paint_at(
    paint: &Paint,
    pal: &scd_paint::Palette,
    t: f32,
    fallback: Color,
) -> Color {
    match paint {
        Paint::Solid(cr) => cr.resolve(pal),
        Paint::LinearGradient(g) if !g.stops.is_empty() => sample_stops(&g.stops, pal, t),
        Paint::RadialGradient(g) if !g.stops.is_empty() => sample_stops(&g.stops, pal, t),
        _ => fallback,
    }
}

fn sample_stops(stops: &[scd_paint::GradientStop], pal: &scd_paint::Palette, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    if stops.len() == 1 || t <= stops[0].offset {
        return stops[0].color.resolve(pal);
    }
    for pair in stops.windows(2) {
        if t <= pair[1].offset {
            let span = (pair[1].offset - pair[0].offset).max(1e-5);
            let local = ((t - pair[0].offset) / span).clamp(0.0, 1.0);
            return pair[0]
                .color
                .resolve(pal)
                .lerp(pair[1].color.resolve(pal), local);
        }
    }
    stops[stops.len() - 1].color.resolve(pal)
}

pub(crate) fn apply_common_slot_style(
    layer: &mut scd_paint::Layer,
    ov: &SlotStyleOverride,
    light_perf: bool,
) {
    if let Some(deg) = ov.rotate {
        layer.style.transform.rotate_deg = deg;
    }
    if let Some(clip) = &ov.clip {
        layer.style.clip = Some(clip.clone());
    }
    if !light_perf {
        if let Some(b) = ov.blur {
            layer.style.blur = b;
        }
        if let Some(b) = ov.backdrop_blur {
            layer.style.backdrop_blur = b;
        }
    }
    if !ov.animations.is_empty() {
        layer.animations.extend(ov.animations.iter().cloned());
    }
}
