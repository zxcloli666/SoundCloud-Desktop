use std::time::Duration;

use scd_paint::{AnimProperty, Animation, CubicBezier, Easing, Keyframe, Palette, Repeat};
use scd_themes::mini_player::{
    AnimPropertySpec, AnimSpec, EasingPreset, EasingSpec, KeyframeValueSpec, RepeatKeyword,
    RepeatSpec,
};

use crate::theme::color::to_color;

pub(crate) fn compile_animations(specs: &[AnimSpec], pal: &Palette, allow: bool) -> Vec<Animation> {
    if !allow {
        return Vec::new();
    }
    specs
        .iter()
        .map(|a| {
            let property = match a.property {
                AnimPropertySpec::Opacity => AnimProperty::Opacity,
                AnimPropertySpec::TranslateX => AnimProperty::TranslateX,
                AnimPropertySpec::TranslateY => AnimProperty::TranslateY,
                AnimPropertySpec::ScaleX => AnimProperty::ScaleX,
                AnimPropertySpec::ScaleY => AnimProperty::ScaleY,
                AnimPropertySpec::RotateDeg => AnimProperty::RotateDeg,
                AnimPropertySpec::Blur => AnimProperty::Blur,
                AnimPropertySpec::BackdropBlur => AnimProperty::BackdropBlur,
                AnimPropertySpec::FillColor => AnimProperty::FillColor,
                AnimPropertySpec::BorderWidth => AnimProperty::BorderWidth,
                AnimPropertySpec::GlowRadius => AnimProperty::GlowRadius,
            };
            let repeat = match a
                .repeat
                .unwrap_or(RepeatSpec::Keyword(RepeatKeyword::Infinite))
            {
                RepeatSpec::Keyword(RepeatKeyword::Once) => Repeat::Once,
                RepeatSpec::Keyword(RepeatKeyword::Infinite) => Repeat::Infinite,
                RepeatSpec::Count(n) => Repeat::Count(n),
            };
            let keyframes = a
                .keyframes
                .iter()
                .map(|kf| {
                    let ease = kf.easing.map_or(Easing::Linear, to_easing);
                    match &kf.value {
                        KeyframeValueSpec::Float(v) => Keyframe::float(kf.at, *v, ease),
                        KeyframeValueSpec::Color(c) => {
                            Keyframe::color(kf.at, to_color(c, pal), ease)
                        }
                    }
                })
                .collect();
            Animation {
                property,
                duration: Duration::from_millis(u64::from(a.duration_ms)),
                delay: Duration::from_millis(u64::from(a.delay_ms.unwrap_or(0))),
                repeat,
                alternate: a.alternate.unwrap_or(false),
                paused: false,
                keyframes,
            }
        })
        .collect()
}

fn to_easing(spec: EasingSpec) -> Easing {
    match spec {
        EasingSpec::Preset(EasingPreset::Linear) => Easing::Linear,
        EasingSpec::Preset(EasingPreset::Ease) => Easing::CubicBezier(CubicBezier::EASE),
        EasingSpec::Preset(EasingPreset::EaseIn) => Easing::CubicBezier(CubicBezier::EASE_IN),
        EasingSpec::Preset(EasingPreset::EaseOut) => Easing::CubicBezier(CubicBezier::EASE_OUT),
        EasingSpec::Preset(EasingPreset::EaseInOut) => {
            Easing::CubicBezier(CubicBezier::EASE_IN_OUT)
        }
        EasingSpec::Preset(EasingPreset::StepStart) => Easing::StepStart,
        EasingSpec::Preset(EasingPreset::StepEnd) => Easing::StepEnd,
        EasingSpec::CubicBezier { cubic_bezier: b } => {
            Easing::CubicBezier(CubicBezier::new(b[0], b[1], b[2], b[3]))
        }
    }
}
