use std::collections::BTreeMap;

use crate::mini_player::limits::{
    MINI_PLAYER_MAX_ASSET_BYTES, MINI_PLAYER_MAX_ASSETS, MINI_PLAYER_MAX_ASSETS_TOTAL_BYTES,
    MINI_PLAYER_MAX_IMAGE_SIDE,
};
use crate::mini_player::types::{
    BorderSpec, ComplexPaintSpec, MiniPlayerTheme, PaintSpec, SceneStateOverride, WindowSpec,
};
use crate::mini_player::types_layer::{DecorKind, DecorLayer, StrokeSpec};
use crate::mini_player::types_slot::{SlotOverride, SlotStateStyle};
use crate::rules::{AssetType, image_size, sniff_asset_type};
use crate::svg_guard::inspect_svg;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiniPlayerAssetKind {
    Svg,
    Raster,
}

pub fn collect_theme_assets(theme: &MiniPlayerTheme) -> BTreeMap<String, MiniPlayerAssetKind> {
    let mut out = BTreeMap::new();
    collect_window(&theme.window, &mut out);
    collect_slots(&theme.slots, &mut out);
    collect_decor_list(&theme.decor_under, &mut out);
    collect_decor_list(&theme.decor_over, &mut out);
    for ov in [
        theme.states.playing.as_ref(),
        theme.states.paused.as_ref(),
        theme.states.game.as_ref(),
        theme.states.game_compact.as_ref(),
        theme.states.game_full.as_ref(),
        theme.states.click_through.as_ref(),
    ]
    .into_iter()
    .flatten()
    {
        collect_state_override(ov, &mut out);
    }
    out
}

pub fn validate_theme_assets<F>(
    theme: &MiniPlayerTheme,
    mut read_asset: F,
) -> (Vec<String>, Vec<String>, Vec<String>)
where
    F: FnMut(&str) -> Option<Vec<u8>>,
{
    let refs = collect_theme_assets(theme);
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let names: Vec<String> = refs.keys().cloned().collect();

    if refs.len() > MINI_PLAYER_MAX_ASSETS {
        errors.push(format!(
            "mini-player uses {} assets, limit is {MINI_PLAYER_MAX_ASSETS}",
            refs.len()
        ));
    }

    let mut total_bytes = 0usize;
    for (name, kind) in &refs {
        let Some(bytes) = read_asset(name) else {
            errors.push(format!(
                "assets/{name}: missing asset referenced by mini-player.json"
            ));
            continue;
        };
        total_bytes = total_bytes.saturating_add(bytes.len());
        if bytes.len() > MINI_PLAYER_MAX_ASSET_BYTES {
            errors.push(format!(
                "assets/{name}: {} bytes exceeds mini-player asset limit {MINI_PLAYER_MAX_ASSET_BYTES}",
                bytes.len()
            ));
        }
        let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
        let expected = AssetType::from_ext(ext);
        let actual = sniff_asset_type(&bytes);
        if expected.is_none() || actual != expected {
            errors.push(format!(
                "assets/{name}: content does not match .{ext} ({actual:?})"
            ));
            continue;
        }
        match (kind, actual) {
            (MiniPlayerAssetKind::Svg, Some(AssetType::Svg)) => match std::str::from_utf8(&bytes) {
                Ok(svg) => {
                    let report = inspect_svg(svg);
                    for err in report.errors {
                        errors.push(format!("assets/{name}: {err}"));
                    }
                    for warn in report.warnings {
                        warnings.push(format!("assets/{name}: {warn}"));
                    }
                }
                Err(_) => errors.push(format!("assets/{name}: is not valid UTF-8")),
            },
            (
                MiniPlayerAssetKind::Raster,
                Some(AssetType::Png | AssetType::Jpeg | AssetType::Webp),
            ) => match image_size(&bytes) {
                Some(sz) => {
                    if sz.width.max(sz.height) > MINI_PLAYER_MAX_IMAGE_SIDE {
                        errors.push(format!(
                            "assets/{name}: {}x{} exceeds mini-player limit {MINI_PLAYER_MAX_IMAGE_SIDE} px",
                            sz.width, sz.height
                        ));
                    }
                }
                None => errors.push(format!("assets/{name}: cannot read image size")),
            },
            (MiniPlayerAssetKind::Svg, _) => {
                errors.push(format!("assets/{name}: expected SVG asset"));
            }
            (MiniPlayerAssetKind::Raster, _) => {
                errors.push(format!(
                    "assets/{name}: mini-player raster assets must be png, jpeg, or webp"
                ));
            }
        }
    }

    if total_bytes > MINI_PLAYER_MAX_ASSETS_TOTAL_BYTES {
        errors.push(format!(
            "mini-player assets total {total_bytes} bytes, limit is {MINI_PLAYER_MAX_ASSETS_TOTAL_BYTES}"
        ));
    }

    (names, errors, warnings)
}

fn collect_state_override(
    ov: &SceneStateOverride,
    out: &mut BTreeMap<String, MiniPlayerAssetKind>,
) {
    if let Some(w) = &ov.window {
        collect_window(w, out);
    }
    collect_slots(&ov.slots, out);
    if let Some(u) = &ov.decor_under {
        collect_decor_list(u, out);
    }
    if let Some(o) = &ov.decor_over {
        collect_decor_list(o, out);
    }
}

fn collect_window(win: &WindowSpec, out: &mut BTreeMap<String, MiniPlayerAssetKind>) {
    if let Some(p) = &win.fill {
        collect_paint(p, out);
    }
    if let Some(b) = &win.border {
        collect_border(b, out);
    }
}

fn collect_slots(
    slots: &BTreeMap<String, SlotOverride>,
    out: &mut BTreeMap<String, MiniPlayerAssetKind>,
) {
    for ov in slots.values() {
        if let Some(p) = &ov.fill {
            collect_paint(p, out);
        }
        if let Some(b) = &ov.border {
            collect_border(b, out);
        }
        if let Some(p) = &ov.bar_fill {
            collect_paint(p, out);
        }
        if let Some(p) = &ov.track_fill {
            collect_paint(p, out);
        }
        for st in [
            ov.hover.as_ref(),
            ov.pressed.as_ref(),
            ov.active.as_ref(),
            ov.playing.as_ref(),
            ov.paused.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            collect_state_style(st, out);
        }
    }
}

fn collect_state_style(st: &SlotStateStyle, out: &mut BTreeMap<String, MiniPlayerAssetKind>) {
    if let Some(p) = &st.fill {
        collect_paint(p, out);
    }
    if let Some(b) = &st.border {
        collect_border(b, out);
    }
}

fn collect_decor_list(layers: &[DecorLayer], out: &mut BTreeMap<String, MiniPlayerAssetKind>) {
    for layer in layers {
        match &layer.kind {
            DecorKind::Rect { fill, border, .. }
            | DecorKind::RoundedRect { fill, border, .. }
            | DecorKind::Ellipse { fill, border, .. } => {
                collect_paint(fill, out);
                if let Some(b) = border {
                    collect_border(b, out);
                }
            }
            DecorKind::Path { fill, stroke, .. } => {
                collect_paint(fill, out);
                if let Some(s) = stroke {
                    collect_stroke(s, out);
                }
            }
            DecorKind::Svg { asset, .. } => {
                out.insert(asset.clone(), MiniPlayerAssetKind::Svg);
            }
            DecorKind::Image { asset, .. } => {
                out.insert(asset.clone(), MiniPlayerAssetKind::Raster);
            }
            DecorKind::Text { .. } => {}
            DecorKind::Group { children, .. } => collect_decor_list(children, out),
        }
        if let Some(h) = &layer.hover {
            collect_state_style(h, out);
        }
        if let Some(p) = &layer.pressed {
            collect_state_style(p, out);
        }
    }
}

fn collect_paint(paint: &PaintSpec, out: &mut BTreeMap<String, MiniPlayerAssetKind>) {
    if let PaintSpec::Complex(ComplexPaintSpec::Image { asset, .. }) = paint {
        out.insert(asset.clone(), MiniPlayerAssetKind::Raster);
    }
}

fn collect_border(border: &BorderSpec, out: &mut BTreeMap<String, MiniPlayerAssetKind>) {
    collect_paint(&border.paint, out);
}

fn collect_stroke(stroke: &StrokeSpec, out: &mut BTreeMap<String, MiniPlayerAssetKind>) {
    collect_paint(&stroke.paint, out);
}
