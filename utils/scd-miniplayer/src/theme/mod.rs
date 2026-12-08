mod anim;
pub(crate) mod color;
mod decor;
mod slots_apply;
mod window;

use std::collections::HashSet;

use scd_native_ui::ThemeTokens;
use scd_paint::{ClipShape, CornerRadii, Palette, Rect, Size};
use scd_themes::mini_player::{BleedEdges, MiniPlayerTheme, SlotsMode, WindowShape};

use crate::model::MiniPlayerModel;
use crate::scene::colors::DeckColors;
use crate::slot_style::WindowChrome;
use crate::slots::{LayoutVariant, MiniPlayerLayout};
use crate::theme::color::{
    build_theme_palette, to_border, to_glows, to_paint, to_path, to_radii, to_shadows,
};
use crate::theme::decor::compile_decor_list;
use crate::theme::slots_apply::{apply_deck_colors, apply_slot_overrides};
use crate::theme::window::{apply_window_dims, default_dims, matching_states};

pub use crate::theme::window::{register_theme_assets, resolve_window_metrics};

pub fn resolve_theme_palette(
    tokens: &ThemeTokens,
    model: &MiniPlayerModel,
    theme: Option<&MiniPlayerTheme>,
) -> Palette {
    build_theme_palette(tokens, model, theme)
}

pub(crate) fn resolve_theme_layout(
    model: &MiniPlayerModel,
    tokens: &ThemeTokens,
    theme: &MiniPlayerTheme,
    asset_prefix: &str,
) -> (MiniPlayerLayout, DeckColors, Palette) {
    let variant = model.layout_variant();
    let pal = build_theme_palette(tokens, model, Some(theme));
    let mut dc = DeckColors::from_tokens(tokens, model.effective_alpha(), model.solid);
    let mut layout = MiniPlayerLayout::for_variant(variant);

    let (mut w, mut h, mut r) = default_dims(variant);
    let mut bleed = BleedEdges::default();
    let mut material = None;
    let mut shape = theme.window.shape.clone();
    let mut win_fill = theme.window.fill.clone();
    let mut win_border = theme.window.border.clone();
    let mut win_shadows = theme.window.shadows.clone().unwrap_or_default();
    let mut win_glows = theme.window.glows.clone().unwrap_or_default();
    let mut show_aura = theme.window.show_aura.unwrap_or(true);
    let mut show_rim = theme.window.show_default_rim.unwrap_or(true);
    let mut show_sheen = theme.window.show_top_sheen.unwrap_or(true);
    let mut show_divider = theme.window.show_divider.unwrap_or(true);

    let apply_base_size = variant != LayoutVariant::GameCompact;
    apply_window_dims(
        &theme.window,
        apply_base_size,
        &mut w,
        &mut h,
        &mut r,
        &mut bleed,
        &mut material,
    );
    let states = matching_states(theme, model);
    for st in &states {
        if let Some(win) = &st.window {
            apply_window_dims(win, true, &mut w, &mut h, &mut r, &mut bleed, &mut material);
            if win.shape.is_some() {
                shape = win.shape.clone();
            }
            if win.fill.is_some() {
                win_fill = win.fill.clone();
            }
            if win.border.is_some() {
                win_border = win.border.clone();
            }
            if let Some(sh) = &win.shadows {
                win_shadows = sh.clone();
            }
            if let Some(gl) = &win.glows {
                win_glows = gl.clone();
            }
            if let Some(v) = win.show_aura {
                show_aura = v;
            }
            if let Some(v) = win.show_default_rim {
                show_rim = v;
            }
            if let Some(v) = win.show_top_sheen {
                show_sheen = v;
            }
            if let Some(v) = win.show_divider {
                show_divider = v;
            }
        }
    }

    let dx = bleed.left;
    let dy = bleed.top;
    layout.size = Size::new(w + bleed.left + bleed.right, h + bleed.top + bleed.bottom);
    let chassis_rect = Rect::new(dx, dy, w, h);
    let (chassis_radii, chassis_path, corner_radius) = match shape.as_ref() {
        Some(WindowShape::Rect) => (CornerRadii::ZERO, None, 0.0),
        Some(WindowShape::Pill) => {
            let pr = h.min(w) * 0.5;
            (CornerRadii::uniform(pr), None, pr)
        }
        Some(WindowShape::RoundedRect { radius }) => {
            let cr = to_radii(radius);
            let max_r = cr
                .top_left
                .max(cr.top_right)
                .max(cr.bottom_right)
                .max(cr.bottom_left);
            (cr, None, max_r)
        }
        Some(WindowShape::Path { commands }) => {
            (CornerRadii::ZERO, Some(to_path(commands, dx, dy)), 0.0)
        }
        None => (CornerRadii::uniform(r), None, r),
    };
    layout.corner_radius = corner_radius;

    let light = model.perf_mode == scd_settings::PerfMode::Light;
    layout.chrome = WindowChrome {
        chassis_rect,
        bleed: [bleed.top, bleed.right, bleed.bottom, bleed.left],
        chassis_radii,
        chassis_path: chassis_path.clone(),
        chassis_fill: win_fill.as_ref().map(|p| to_paint(p, &pal, asset_prefix)),
        chassis_border: win_border
            .as_ref()
            .map(|b| to_border(b, &pal, asset_prefix)),
        chassis_shadows: if light {
            Vec::new()
        } else {
            to_shadows(&win_shadows, &pal)
        },
        chassis_glows: if light {
            Vec::new()
        } else {
            to_glows(&win_glows, &pal)
        },
        show_aura,
        show_default_rim: show_rim,
        show_top_sheen: show_sheen,
        show_divider,
        material,
    };

    let explicit_mode = theme.slots_mode == Some(SlotsMode::Explicit);
    if explicit_mode {
        for slot in layout.slots.values_mut() {
            if !slot.required {
                slot.visible = false;
            }
        }
    }
    for slot in layout.slots.values_mut() {
        slot.rect = Rect::new(
            slot.rect.x + dx,
            slot.rect.y + dy,
            slot.rect.width,
            slot.rect.height,
        );
    }

    let chassis_clip = match chassis_path {
        Some(path) => ClipShape::Path(path),
        None => ClipShape::RoundedRect {
            rect: chassis_rect,
            radii: chassis_radii,
        },
    };
    let playing = model.logged_in && model.track.as_ref().is_some_and(|t| t.playing);
    let allow_anims = model.animations_allowed();

    if let Some(colors) = &theme.colors {
        apply_deck_colors(&mut dc, colors, &pal);
    }
    apply_slot_overrides(
        &mut layout,
        &theme.slots,
        &pal,
        playing,
        allow_anims,
        apply_base_size,
        explicit_mode,
        &chassis_clip,
        (dx, dy),
        asset_prefix,
    );

    let mut hidden_ids: HashSet<&str> = HashSet::new();
    for st in &states {
        for id in &st.hide_decor {
            hidden_ids.insert(id.as_str());
        }
    }
    layout.decor_under = compile_decor_list(
        &theme.decor_under,
        &hidden_ids,
        &pal,
        tokens,
        &chassis_clip,
        (dx, dy),
        asset_prefix,
        model,
    );
    layout.decor_over = compile_decor_list(
        &theme.decor_over,
        &hidden_ids,
        &pal,
        tokens,
        &chassis_clip,
        (dx, dy),
        asset_prefix,
        model,
    );
    let empty_hidden: HashSet<&str> = HashSet::new();
    for st in &states {
        if let Some(colors) = &st.colors {
            apply_deck_colors(&mut dc, colors, &pal);
        }
        apply_slot_overrides(
            &mut layout,
            &st.slots,
            &pal,
            playing,
            allow_anims,
            true,
            explicit_mode,
            &chassis_clip,
            (dx, dy),
            asset_prefix,
        );
        if let Some(under) = &st.decor_under {
            layout.decor_under.extend(compile_decor_list(
                under,
                &empty_hidden,
                &pal,
                tokens,
                &chassis_clip,
                (dx, dy),
                asset_prefix,
                model,
            ));
        }
        if let Some(over) = &st.decor_over {
            layout.decor_over.extend(compile_decor_list(
                over,
                &empty_hidden,
                &pal,
                tokens,
                &chassis_clip,
                (dx, dy),
                asset_prefix,
                model,
            ));
        }
    }

    (layout, dc, pal)
}
