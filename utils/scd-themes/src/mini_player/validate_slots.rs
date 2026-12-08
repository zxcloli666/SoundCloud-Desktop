use std::collections::BTreeMap;

use crate::mini_player::limits::{
    COMPACT_DEFAULT_RECTS, DEFAULT_COMPACT_HEIGHT, DEFAULT_COMPACT_WIDTH, DEFAULT_FULL_HEIGHT,
    DEFAULT_FULL_WIDTH, FULL_DEFAULT_RECTS, MINI_PLAYER_MAX_ANIMATIONS, MINI_PLAYER_MAX_LAYERS,
    MINI_PLAYER_SLOT_NAMES, REQUIRED_SLOTS, default_rect_for, is_required_slot, is_valid_slot,
    min_slot_size,
};
use crate::mini_player::types::{MiniPlayerTheme, RectSpec, SceneStateOverride, SlotsMode};
use crate::mini_player::types_slot::SlotOverride;
use crate::mini_player::validate_hits::{
    VariantCheck, check_hit_occlusion, count_decor_stats, resolve_decor_for_variant,
};
use crate::mini_player::validate_props::validate_slot_override;

pub(crate) fn validate_variants_and_slots(theme: &MiniPlayerTheme, errors: &mut Vec<String>) {
    validate_slot_map(&theme.slots, &theme.palette, "slots", errors);
    let states: &[(&str, Option<&SceneStateOverride>)] = &[
        ("states.playing", theme.states.playing.as_ref()),
        ("states.paused", theme.states.paused.as_ref()),
        ("states.game", theme.states.game.as_ref()),
        ("states.gameCompact", theme.states.game_compact.as_ref()),
        ("states.gameFull", theme.states.game_full.as_ref()),
        ("states.clickThrough", theme.states.click_through.as_ref()),
    ];
    for &(prefix, maybe) in states {
        if let Some(ov) = maybe {
            validate_slot_map(
                &ov.slots,
                &theme.palette,
                &format!("{prefix}.slots"),
                errors,
            );
        }
    }

    for variant in [
        VariantCheck::Normal,
        VariantCheck::GameFull,
        VariantCheck::GameCompact,
    ] {
        validate_variant(theme, variant, errors);
    }
}

fn validate_slot_map(
    slots: &BTreeMap<String, SlotOverride>,
    pal: &BTreeMap<String, String>,
    at: &str,
    errors: &mut Vec<String>,
) {
    for (name, ov) in slots {
        if !is_valid_slot(name) {
            errors.push(format!("{at}.{name}: unknown slot"));
            continue;
        }
        if is_required_slot(name) && ov.visible == Some(false) {
            errors.push(format!(
                "{at}.{name}: required slot '{name}' cannot be hidden"
            ));
        }
        validate_slot_override(ov, pal, &format!("{at}.{name}"), errors);
    }
}

fn resolve_window_size(theme: &MiniPlayerTheme, variant: VariantCheck) -> (f32, f32) {
    let compact = variant.is_compact();
    let (mut win_w, mut win_h) = if compact {
        (DEFAULT_COMPACT_WIDTH, DEFAULT_COMPACT_HEIGHT)
    } else {
        (DEFAULT_FULL_WIDTH, DEFAULT_FULL_HEIGHT)
    };
    let mut apply = |w: &crate::mini_player::types::WindowSpec| {
        if let Some(v) = w.width {
            win_w = v;
        }
        if let Some(v) = w.height {
            win_h = v;
        }
    };
    if !compact {
        apply(&theme.window);
    }
    if matches!(variant, VariantCheck::GameFull | VariantCheck::GameCompact)
        && let Some(g) = &theme.states.game
        && let Some(w) = &g.window
    {
        apply(w);
    }
    match variant {
        VariantCheck::GameCompact => {
            if let Some(gc) = &theme.states.game_compact
                && let Some(w) = &gc.window
            {
                apply(w);
            }
        }
        VariantCheck::GameFull => {
            if let Some(gf) = &theme.states.game_full
                && let Some(w) = &gf.window
            {
                apply(w);
            }
        }
        VariantCheck::Normal => {}
    }
    (win_w, win_h)
}

fn validate_variant(theme: &MiniPlayerTheme, variant: VariantCheck, errors: &mut Vec<String>) {
    let label = variant.label();
    let compact = variant.is_compact();
    let (win_w, win_h) = resolve_window_size(theme, variant);

    let mut rects: BTreeMap<&str, RectSpec> = BTreeMap::new();
    let mut visible: BTreeMap<&str, bool> = BTreeMap::new();
    let mut slot_anims = 0usize;
    let explicit = theme.slots_mode == Some(SlotsMode::Explicit);

    if !explicit {
        let defaults = if compact {
            COMPACT_DEFAULT_RECTS
        } else {
            FULL_DEFAULT_RECTS
        };
        for &(name, r) in defaults {
            rects.insert(
                name,
                RectSpec {
                    x: r[0],
                    y: r[1],
                    width: r[2],
                    height: r[3],
                },
            );
            visible.insert(name, true);
        }
    }

    let mut apply_slots = |map: &BTreeMap<String, SlotOverride>, inherit_rect: bool| {
        for (k, ov) in map {
            let Some(&slot_name) = MINI_PLAYER_SLOT_NAMES.iter().find(|&&s| s == k.as_str()) else {
                continue;
            };
            if inherit_rect {
                if let Some(r) = ov.rect {
                    rects.insert(slot_name, r);
                } else if let Some(sz) = ov.size {
                    let base = rects.get(slot_name).copied().or_else(|| {
                        default_rect_for(slot_name, compact).map(|r| RectSpec {
                            x: r[0],
                            y: r[1],
                            width: r[2],
                            height: r[3],
                        })
                    });
                    if let Some(mut r) = base {
                        r.width = sz.width;
                        r.height = sz.height;
                        rects.insert(slot_name, r);
                    }
                } else if explicit
                    && !rects.contains_key(slot_name)
                    && let Some(r) = default_rect_for(slot_name, compact)
                {
                    rects.insert(
                        slot_name,
                        RectSpec {
                            x: r[0],
                            y: r[1],
                            width: r[2],
                            height: r[3],
                        },
                    );
                }
            }
            if let Some(v) = ov.visible {
                visible.insert(slot_name, v);
            } else if explicit {
                visible.entry(slot_name).or_insert(true);
            }
            slot_anims += ov.animations.len();
        }
    };

    apply_slots(&theme.slots, !compact);
    if matches!(variant, VariantCheck::GameFull | VariantCheck::GameCompact)
        && let Some(g) = &theme.states.game
    {
        apply_slots(&g.slots, !compact);
    }
    match variant {
        VariantCheck::GameCompact => {
            if let Some(gc) = &theme.states.game_compact {
                apply_slots(&gc.slots, true);
            }
        }
        VariantCheck::GameFull => {
            if let Some(gf) = &theme.states.game_full {
                apply_slots(&gf.slots, true);
            }
        }
        VariantCheck::Normal => {}
    }

    for &req in REQUIRED_SLOTS {
        if visible.get(req).copied() != Some(true) {
            if explicit && !rects.contains_key(req) {
                errors.push(format!("{label}: missing required slot '{req}'"));
            } else {
                errors.push(format!("{label}: required slot '{req}' cannot be hidden"));
            }
            continue;
        }
        let Some(r) = rects.get(req).copied() else {
            errors.push(format!("{label}: missing required slot '{req}'"));
            continue;
        };
        let (min_w, min_h) = min_slot_size(req, compact);
        if r.width < min_w || r.height < min_h {
            errors.push(format!(
                "{label}: required slot '{req}' size {}x{} is smaller than {min_w}x{min_h}",
                r.width, r.height
            ));
        }
        if r.x < -0.5 || r.y < -0.5 || r.x + r.width > win_w + 0.5 || r.y + r.height > win_h + 0.5 {
            errors.push(format!(
                "{label}: required slot '{req}' is outside the window ({win_w}x{win_h})"
            ));
        }
    }

    let extra_slot_anims = [theme.states.playing.as_ref(), theme.states.paused.as_ref()]
        .into_iter()
        .flatten()
        .map(|s| s.slots.values().map(|o| o.animations.len()).sum::<usize>())
        .max()
        .unwrap_or(0);

    let (under, over) = resolve_decor_for_variant(theme, variant);
    let mut layer_count = 0usize;
    let mut anim_count = slot_anims + extra_slot_anims;
    let mut interactive_decor: Vec<(&str, RectSpec)> = Vec::new();
    for layer in under {
        count_decor_stats(layer, &mut layer_count, &mut anim_count, None);
    }
    for layer in over {
        count_decor_stats(
            layer,
            &mut layer_count,
            &mut anim_count,
            Some(&mut interactive_decor),
        );
    }
    if layer_count > MINI_PLAYER_MAX_LAYERS {
        errors.push(format!(
            "{label}: decor layer count {layer_count} exceeds limit {MINI_PLAYER_MAX_LAYERS}"
        ));
    }
    if anim_count > MINI_PLAYER_MAX_ANIMATIONS {
        errors.push(format!(
            "{label}: animation count {anim_count} exceeds limit {MINI_PLAYER_MAX_ANIMATIONS}"
        ));
    }

    check_hit_occlusion(label, &rects, &visible, &interactive_decor, errors);
}
