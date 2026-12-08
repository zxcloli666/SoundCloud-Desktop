use std::collections::{BTreeMap, BTreeSet};

use crate::mini_player::limits::{REQUIRED_SLOTS, is_interactive_slot};
use crate::mini_player::types::{MiniPlayerTheme, RectSpec, SceneStateOverride};
use crate::mini_player::types_layer::{DecorKind, DecorLayer, LayerCondition, PathCmd};

#[derive(Clone, Copy)]
pub(crate) enum VariantCheck {
    Normal,
    GameFull,
    GameCompact,
}

impl VariantCheck {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::GameFull => "gameFull",
            Self::GameCompact => "gameCompact",
        }
    }

    pub(crate) fn is_compact(self) -> bool {
        matches!(self, Self::GameCompact)
    }
}

pub(crate) fn resolve_decor_for_variant<'a>(
    theme: &'a MiniPlayerTheme,
    variant: VariantCheck,
) -> (Vec<&'a DecorLayer>, Vec<&'a DecorLayer>) {
    let mut under: Vec<&'a DecorLayer> = theme.decor_under.iter().collect();
    let mut over: Vec<&'a DecorLayer> = theme.decor_over.iter().collect();
    let mut hidden: BTreeSet<&str> = BTreeSet::new();

    let mut apply_ov = |ov: &'a SceneStateOverride| {
        if let Some(u) = &ov.decor_under {
            under = u.iter().collect();
        }
        if let Some(o) = &ov.decor_over {
            over = o.iter().collect();
        }
        for id in &ov.hide_decor {
            hidden.insert(id.as_str());
        }
    };
    if matches!(variant, VariantCheck::GameFull | VariantCheck::GameCompact)
        && let Some(g) = &theme.states.game
    {
        apply_ov(g);
    }
    match variant {
        VariantCheck::GameCompact => {
            if let Some(gc) = &theme.states.game_compact {
                apply_ov(gc);
            }
        }
        VariantCheck::GameFull => {
            if let Some(gf) = &theme.states.game_full {
                apply_ov(gf);
            }
        }
        VariantCheck::Normal => {}
    }

    let keep = |layer: &&DecorLayer| {
        !hidden.contains(layer.id.as_str()) && condition_possible(layer.when, variant)
    };
    under.retain(keep);
    over.retain(keep);
    (under, over)
}

fn condition_possible(cond: Option<LayerCondition>, variant: VariantCheck) -> bool {
    match (cond, variant) {
        (None, _) => true,
        (Some(LayerCondition::Playing | LayerCondition::Paused), _) => true,
        (Some(LayerCondition::Normal), VariantCheck::Normal) => true,
        (Some(LayerCondition::Normal), _) => false,
        (Some(LayerCondition::Game), VariantCheck::Normal) => false,
        (Some(LayerCondition::Game), _) => true,
        (Some(LayerCondition::GameCompact), VariantCheck::GameCompact) => true,
        (Some(LayerCondition::GameCompact), _) => false,
        (Some(LayerCondition::GameFull), VariantCheck::GameFull) => true,
        (Some(LayerCondition::GameFull), _) => false,
        (Some(LayerCondition::ClickThrough), VariantCheck::Normal) => false,
        (Some(LayerCondition::ClickThrough), _) => true,
        (Some(LayerCondition::NotClickThrough), _) => true,
    }
}

pub(crate) fn count_decor_stats<'a>(
    layer: &'a DecorLayer,
    layers: &mut usize,
    anims: &mut usize,
    mut hit_out: Option<&mut Vec<(&'a str, RectSpec)>>,
) {
    *layers += 1;
    *anims += layer.animations.len();
    if layer.interactive == Some(true)
        && let Some(out) = hit_out.as_mut()
        && let Some(r) = decor_bounds(layer)
    {
        out.push((layer.id.as_str(), r));
    }
    if let DecorKind::Group { children, .. } = &layer.kind {
        for ch in children {
            count_decor_stats(ch, layers, anims, hit_out.as_deref_mut());
        }
    }
}

pub(crate) fn check_hit_occlusion(
    label: &str,
    rects: &BTreeMap<&str, RectSpec>,
    visible: &BTreeMap<&str, bool>,
    interactive_decor: &[(&str, RectSpec)],
    errors: &mut Vec<String>,
) {
    for &req in REQUIRED_SLOTS {
        let Some(rr) = rects.get(req).copied() else {
            continue;
        };
        for &(id, dr) in interactive_decor {
            if rects_intersect(rr, dr) {
                errors.push(format!(
                    "{label}: required slot '{req}' is covered by interactive layer '{id}'"
                ));
            }
        }
        if !is_interactive_slot(req) {
            continue;
        }
        for (&other, &or) in rects {
            if other == req
                || !is_interactive_slot(other)
                || visible.get(other).copied() != Some(true)
                || slots_mutually_exclusive(req, other)
            {
                continue;
            }
            if rects_overlap_significantly(rr, or) {
                errors.push(format!(
                    "{label}: required slot '{req}' hit area is covered by '{other}'"
                ));
            }
        }
    }
}

fn decor_bounds(layer: &DecorLayer) -> Option<RectSpec> {
    match &layer.kind {
        DecorKind::Rect { rect, .. }
        | DecorKind::RoundedRect { rect, .. }
        | DecorKind::Ellipse { rect, .. }
        | DecorKind::Svg { rect, .. }
        | DecorKind::Image { rect, .. }
        | DecorKind::Text { rect, .. } => Some(*rect),
        DecorKind::Path { commands, .. } => path_bounds(commands),
        DecorKind::Group { bounds, .. } => *bounds,
    }
}

fn path_bounds(cmds: &[PathCmd]) -> Option<RectSpec> {
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let mut push = |x: f32, y: f32| {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    };
    for cmd in cmds {
        match *cmd {
            PathCmd::Move { x, y } | PathCmd::Line { x, y } => push(x, y),
            PathCmd::Quad { cx, cy, x, y } => {
                push(cx, cy);
                push(x, y);
            }
            PathCmd::Cubic {
                c1x,
                c1y,
                c2x,
                c2y,
                x,
                y,
            } => {
                push(c1x, c1y);
                push(c2x, c2y);
                push(x, y);
            }
            PathCmd::Close => {}
        }
    }
    (min_x.is_finite() && max_x > min_x && max_y > min_y).then_some(RectSpec {
        x: min_x,
        y: min_y,
        width: max_x - min_x,
        height: max_y - min_y,
    })
}

fn slots_mutually_exclusive(a: &str, b: &str) -> bool {
    let is_empty_cta = |s: &str| matches!(s, "empty-wave" | "empty-open");
    if is_empty_cta(a) || is_empty_cta(b) {
        return true;
    }
    matches!((a, b), ("seek", "time-total") | ("time-total", "seek"))
}

fn rects_intersect(a: RectSpec, b: RectSpec) -> bool {
    let x1 = a.x.max(b.x);
    let y1 = a.y.max(b.y);
    let x2 = (a.x + a.width).min(b.x + b.width);
    let y2 = (a.y + a.height).min(b.y + b.height);
    x2 > x1 + 0.5 && y2 > y1 + 0.5
}

fn rects_overlap_significantly(target: RectSpec, other: RectSpec) -> bool {
    let x1 = target.x.max(other.x);
    let y1 = target.y.max(other.y);
    let x2 = (target.x + target.width).min(other.x + other.width);
    let y2 = (target.y + target.height).min(other.y + other.height);
    if x2 <= x1 + 0.5 || y2 <= y1 + 0.5 {
        return false;
    }
    let inter = (x2 - x1) * (y2 - y1);
    let area = (target.width * target.height).max(1.0);
    inter / area > 0.25
}
