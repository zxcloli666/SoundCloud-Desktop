use std::collections::BTreeMap;

use scd_paint::{ClipShape, Palette, Rect, StateOverride};
use scd_themes::mini_player::{DeckColorsOverride, SlotOverride, SlotStateStyle};

use crate::scene::colors::DeckColors;
use crate::slots::{MiniPlayerLayout, SlotId};
use crate::theme::anim::compile_animations;
use crate::theme::color::{
    to_border, to_clip, to_color, to_color_ref, to_glows, to_paint, to_radii, to_shadows,
};

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_slot_overrides(
    layout: &mut MiniPlayerLayout,
    overrides: &BTreeMap<String, SlotOverride>,
    pal: &Palette,
    playing: bool,
    allow_anims: bool,
    apply_geometry: bool,
    explicit_mode: bool,
    chassis_clip: &ClipShape,
    (dx, dy): (f32, f32),
    asset_prefix: &str,
) {
    for (name, ov) in overrides {
        let Some(id) = SlotId::from_name(name) else {
            continue;
        };
        let Some(slot) = layout.slots.get_mut(&id) else {
            continue;
        };
        if let Some(v) = ov.visible {
            slot.visible = if slot.required { true } else { v };
        } else if explicit_mode {
            slot.visible = true;
        }
        if apply_geometry {
            if let Some(r) = ov.rect {
                slot.rect = Rect::new(r.x + dx, r.y + dy, r.width, r.height);
            } else if let Some(sz) = ov.size {
                slot.rect = Rect::new(slot.rect.x, slot.rect.y, sz.width, sz.height);
            }
        }

        let st = &mut slot.style;
        if let Some(r) = &ov.radius {
            st.radii = Some(to_radii(r));
        }
        if let Some(f) = &ov.fill {
            st.fill = Some(to_paint(f, pal, asset_prefix));
        }
        if let Some(b) = &ov.border {
            st.border = Some(to_border(b, pal, asset_prefix));
        }
        if let Some(c) = &ov.fg {
            st.fg = Some(to_color_ref(c, pal));
        }
        if let Some(c) = &ov.accent {
            st.accent = Some(to_color_ref(c, pal));
        }
        if let Some(c) = &ov.secondary_fg {
            st.secondary_fg = Some(to_color_ref(c, pal));
        }
        if let Some(f) = &ov.bar_fill {
            st.bar_fill = Some(to_paint(f, pal, asset_prefix));
        }
        if let Some(f) = &ov.track_fill {
            st.track_fill = Some(to_paint(f, pal, asset_prefix));
        }
        if let Some(op) = ov.opacity {
            st.opacity = Some(op);
        }
        if let Some(b) = ov.blur {
            st.blur = Some(b);
        }
        if let Some(b) = ov.backdrop_blur {
            st.backdrop_blur = Some(b);
        }
        if let Some(deg) = ov.rotate {
            st.rotate = Some(deg);
        }
        if let Some(c) = &ov.clip {
            st.clip = Some(to_clip(c, chassis_clip, dx, dy));
        }
        if let Some(fs) = ov.font_size {
            st.font_size = Some(fs);
        }
        if let Some(fw) = ov.font_weight {
            st.font_weight = Some(fw);
        }
        if let Some(ls) = ov.letter_spacing {
            st.letter_spacing = Some(ls);
        }
        if let Some(sh) = &ov.shadows {
            st.shadows = to_shadows(sh, pal);
        }
        if let Some(gl) = &ov.glows {
            st.glows = to_glows(gl, pal);
        }
        if let Some(h) = &ov.hover {
            st.hover = Some(to_state_override(h, pal, asset_prefix));
            if let Some(c) = &h.fg {
                st.hover_fg = Some(to_color_ref(c, pal));
            }
        }
        if let Some(p) = &ov.pressed {
            st.pressed = Some(to_state_override(p, pal, asset_prefix));
            if let Some(c) = &p.fg {
                st.pressed_fg = Some(to_color_ref(c, pal));
            }
        }
        if let Some(a) = &ov.active {
            if let Some(f) = &a.fill {
                st.active_fill = Some(to_paint(f, pal, asset_prefix));
            }
            if let Some(b) = &a.border {
                st.active_border = Some(to_border(b, pal, asset_prefix));
            }
            if let Some(c) = &a.fg {
                st.active_fg = Some(to_color_ref(c, pal));
            }
        }
        if let Some(g) = ov.gloss {
            st.gloss = Some(g);
        }
        let play_state = if playing { &ov.playing } else { &ov.paused };
        if let Some(ps) = play_state {
            if let Some(op) = ps.opacity {
                st.opacity = Some(op);
            }
            if let Some(f) = &ps.fill {
                st.fill = Some(to_paint(f, pal, asset_prefix));
            }
            if let Some(b) = &ps.border {
                st.border = Some(to_border(b, pal, asset_prefix));
            }
            if let Some(g) = &ps.glow {
                st.glows.push(scd_paint::Glow::new(
                    g.radius,
                    g.spread,
                    to_color_ref(&g.color, pal),
                ));
            }
            if let Some(c) = &ps.fg {
                st.fg = Some(to_color_ref(c, pal));
            }
        }
        if !ov.animations.is_empty() {
            st.animations = compile_animations(&ov.animations, pal, allow_anims);
        }
    }
}

pub(crate) fn to_state_override(
    st: &SlotStateStyle,
    pal: &Palette,
    asset_prefix: &str,
) -> StateOverride {
    StateOverride {
        opacity: st.opacity,
        scale: st.scale,
        translate_x: st.translate_x,
        translate_y: st.translate_y,
        fill: st.fill.as_ref().map(|f| to_paint(f, pal, asset_prefix)),
        border: st.border.as_ref().map(|b| to_border(b, pal, asset_prefix)),
        glow: st
            .glow
            .as_ref()
            .map(|g| scd_paint::Glow::new(g.radius, g.spread, to_color_ref(&g.color, pal))),
        text_color: st.fg.as_deref().map(|c| to_color_ref(c, pal)),
        svg_tint: st.fg.as_deref().map(|c| to_color_ref(c, pal)),
    }
}

pub(crate) fn apply_deck_colors(dc: &mut DeckColors, ov: &DeckColorsOverride, pal: &Palette) {
    macro_rules! set_color {
        ($src:expr, $dst:expr) => {
            if let Some(raw) = $src.as_deref() {
                $dst = to_color(raw, pal);
            }
        };
    }
    set_color!(ov.rim, dc.rim);
    set_color!(ov.sheen, dc.sheen);
    set_color!(ov.bay_bg, dc.bay_bg);
    set_color!(ov.bay_border, dc.bay_border);
    set_color!(ov.key_top, dc.key_top);
    set_color!(ov.key_bot, dc.key_bot);
    set_color!(ov.key_border, dc.key_border);
    set_color!(ov.key_hover, dc.key_hover);
    set_color!(ov.key_pressed, dc.key_pressed);
    set_color!(ov.key_fg, dc.key_fg);
    set_color!(ov.key_shadow, dc.key_shadow);
    set_color!(ov.active_bg, dc.active_bg);
    set_color!(ov.active_border, dc.active_border);
    set_color!(ov.active_fg, dc.active_fg);
    set_color!(ov.divider, dc.divider);
    set_color!(ov.bar_idle, dc.bar_idle);
    set_color!(ov.vol_seg_idle, dc.vol_seg_idle);
    set_color!(ov.vol_seg_on, dc.vol_seg_on);
    set_color!(ov.upnext_bg, dc.upnext_bg);
    set_color!(ov.upnext_hover, dc.upnext_hover);
    set_color!(ov.upnext_border, dc.upnext_border);
    set_color!(ov.grip_dot, dc.grip_dot);
    set_color!(ov.vu_bg, dc.vu_bg);
    set_color!(ov.vu_border, dc.vu_border);
}
