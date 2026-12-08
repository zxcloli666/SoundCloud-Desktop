use std::collections::BTreeMap;

use crate::mini_player::color::validate_color_spec;
use crate::mini_player::limits::{
    MINI_PLAYER_MAX_ANIM_DURATION_MS, MINI_PLAYER_MAX_BLUR, MINI_PLAYER_MAX_KEYFRAMES,
    MINI_PLAYER_MAX_SHADOW_BLUR, MINI_PLAYER_MIN_ANIM_DURATION_MS,
};
use crate::mini_player::types_layer::{AnimPropertySpec, AnimSpec, EasingSpec, KeyframeValueSpec};

pub(crate) fn validate_animations(
    anims: &[AnimSpec],
    pal: &BTreeMap<String, String>,
    at: &str,
    errors: &mut Vec<String>,
) {
    for (idx, anim) in anims.iter().enumerate() {
        let loc = format!("{at}[{idx}]");
        if !(MINI_PLAYER_MIN_ANIM_DURATION_MS..=MINI_PLAYER_MAX_ANIM_DURATION_MS)
            .contains(&anim.duration_ms)
        {
            errors.push(format!(
                "{loc}.durationMs: {} must be within {}..={}",
                anim.duration_ms,
                MINI_PLAYER_MIN_ANIM_DURATION_MS,
                MINI_PLAYER_MAX_ANIM_DURATION_MS
            ));
        }
        if let Some(delay) = anim.delay_ms
            && delay > MINI_PLAYER_MAX_ANIM_DURATION_MS
        {
            errors.push(format!(
                "{loc}.delayMs: {delay} exceeds limit {MINI_PLAYER_MAX_ANIM_DURATION_MS}"
            ));
        }
        if anim.keyframes.len() < 2 || anim.keyframes.len() > MINI_PLAYER_MAX_KEYFRAMES {
            errors.push(format!(
                "{loc}.keyframes: must have 2..={MINI_PLAYER_MAX_KEYFRAMES} keyframes"
            ));
            continue;
        }
        let mut prev_at = -1.0_f32;
        for (kidx, kf) in anim.keyframes.iter().enumerate() {
            let kloc = format!("{loc}.keyframes[{kidx}]");
            if !kf.at.is_finite() || !(0.0..=1.0).contains(&kf.at) {
                errors.push(format!("{kloc}.at: must be within 0..=1"));
            } else if kf.at < prev_at {
                errors.push(format!("{kloc}.at: keyframes must be sorted"));
            }
            prev_at = kf.at;
            if let Some(EasingSpec::CubicBezier { cubic_bezier: cb }) = kf.easing
                && (!cb.iter().all(|v| v.is_finite())
                    || !(0.0..=1.0).contains(&cb[0])
                    || !(0.0..=1.0).contains(&cb[2]))
            {
                errors.push(format!("{kloc}.easing: cubicBezier x1/x2 must be in 0..=1"));
            }
            validate_keyframe_value(anim.property, &kf.value, pal, &kloc, errors);
        }
    }
}

fn validate_keyframe_value(
    prop: AnimPropertySpec,
    val: &KeyframeValueSpec,
    pal: &BTreeMap<String, String>,
    at: &str,
    errors: &mut Vec<String>,
) {
    match (prop, val) {
        (AnimPropertySpec::FillColor, KeyframeValueSpec::Color(c)) => {
            validate_color_spec(c, pal, &format!("{at}.value"), errors);
        }
        (AnimPropertySpec::FillColor, KeyframeValueSpec::Float(_)) => {
            errors.push(format!("{at}.value: fill-color animation requires a color"));
        }
        (_, KeyframeValueSpec::Color(_)) => {
            errors.push(format!("{at}.value: numeric animation requires a number"));
        }
        (_, KeyframeValueSpec::Float(v)) => {
            if !v.is_finite() {
                errors.push(format!("{at}.value: must be finite"));
                return;
            }
            match prop {
                AnimPropertySpec::Opacity if !(0.0..=1.0).contains(v) => {
                    errors.push(format!("{at}.value: opacity must be in 0..=1"));
                }
                AnimPropertySpec::Blur | AnimPropertySpec::BackdropBlur
                    if !(0.0..=MINI_PLAYER_MAX_BLUR).contains(v) =>
                {
                    errors.push(format!(
                        "{at}.value: blur must be in 0..={MINI_PLAYER_MAX_BLUR}"
                    ));
                }
                AnimPropertySpec::GlowRadius
                    if !(0.0..=MINI_PLAYER_MAX_SHADOW_BLUR).contains(v) =>
                {
                    errors.push(format!(
                        "{at}.value: glow-radius must be in 0..={MINI_PLAYER_MAX_SHADOW_BLUR}"
                    ));
                }
                AnimPropertySpec::ScaleX | AnimPropertySpec::ScaleY if !(0.0..=4.0).contains(v) => {
                    errors.push(format!("{at}.value: scale must be in 0..=4"));
                }
                AnimPropertySpec::BorderWidth if !(0.0..=16.0).contains(v) => {
                    errors.push(format!("{at}.value: border-width must be in 0..=16"));
                }
                _ => {}
            }
        }
    }
}
