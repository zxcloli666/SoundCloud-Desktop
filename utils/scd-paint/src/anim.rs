use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::color::Color;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CubicBezier {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl CubicBezier {
    pub const LINEAR: Self = Self::new(0.0, 0.0, 1.0, 1.0);
    pub const EASE: Self = Self::new(0.25, 0.1, 0.25, 1.0);
    pub const EASE_IN: Self = Self::new(0.42, 0.0, 1.0, 1.0);
    pub const EASE_OUT: Self = Self::new(0.0, 0.0, 0.58, 1.0);
    pub const EASE_IN_OUT: Self = Self::new(0.42, 0.0, 0.58, 1.0);

    pub const fn new(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self { x1, y1, x2, y2 }
    }

    pub fn sample(self, x: f32) -> f32 {
        if x <= 0.0 {
            return 0.0;
        }
        if x >= 1.0 {
            return 1.0;
        }
        let mut t = x;
        for _ in 0..8 {
            let err = cubic_eval(self.x1, self.x2, t) - x;
            if err.abs() < 1e-5 {
                return cubic_eval(self.y1, self.y2, t);
            }
            let deriv = cubic_deriv(self.x1, self.x2, t);
            if deriv.abs() < 1e-6 {
                break;
            }
            t = (t - err / deriv).clamp(0.0, 1.0);
        }
        let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
        for _ in 0..16 {
            let mid = (lo + hi) * 0.5;
            if cubic_eval(self.x1, self.x2, mid) < x {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        cubic_eval(self.y1, self.y2, (lo + hi) * 0.5)
    }
}

fn cubic_eval(p1: f32, p2: f32, t: f32) -> f32 {
    let inv = 1.0 - t;
    3.0 * inv * inv * t * p1 + 3.0 * inv * t * t * p2 + t * t * t
}

fn cubic_deriv(p1: f32, p2: f32, t: f32) -> f32 {
    let inv = 1.0 - t;
    3.0 * inv * inv * p1 + 6.0 * inv * t * (p2 - p1) + 3.0 * t * t * (1.0 - p2)
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Easing {
    #[default]
    Linear,
    CubicBezier(CubicBezier),
    StepStart,
    StepEnd,
}

impl Easing {
    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::CubicBezier(b) => b.sample(t),
            Self::StepStart => {
                if t > 0.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Self::StepEnd => {
                if t >= 1.0 {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnimProperty {
    Opacity,
    TranslateX,
    TranslateY,
    ScaleX,
    ScaleY,
    RotateDeg,
    Blur,
    BackdropBlur,
    FillColor,
    BorderWidth,
    GlowRadius,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum KeyframeValue {
    Float(f32),
    Color(Color),
}

impl KeyframeValue {
    pub fn lerp(self, other: Self, t: f32) -> Self {
        match (self, other) {
            (Self::Float(a), Self::Float(b)) => Self::Float(a + (b - a) * t),
            (Self::Color(a), Self::Color(b)) => Self::Color(a.lerp(b, t)),
            _ => {
                if t < 0.5 {
                    self
                } else {
                    other
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Keyframe {
    pub progress: f32,
    pub value: KeyframeValue,
    pub easing: Easing,
}

impl Keyframe {
    pub fn float(progress: f32, value: f32, easing: Easing) -> Self {
        Self {
            progress: progress.clamp(0.0, 1.0),
            value: KeyframeValue::Float(value),
            easing,
        }
    }

    pub fn color(progress: f32, value: Color, easing: Easing) -> Self {
        Self {
            progress: progress.clamp(0.0, 1.0),
            value: KeyframeValue::Color(value),
            easing,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Repeat {
    #[default]
    Once,
    Count(u32),
    Infinite,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Animation {
    pub property: AnimProperty,
    pub duration: Duration,
    pub delay: Duration,
    pub repeat: Repeat,
    pub alternate: bool,
    pub paused: bool,
    pub keyframes: Vec<Keyframe>,
}

impl Animation {
    pub fn sample(&self, now: Duration) -> Option<KeyframeValue> {
        if self.keyframes.is_empty() || self.duration.is_zero() {
            return None;
        }
        let raw_p = self.progress_at(now)?;
        Some(sample_keyframes(&self.keyframes, raw_p))
    }

    pub fn next_deadline(&self, now: Duration, frame_step: Duration) -> Option<Duration> {
        if self.paused || self.keyframes.len() < 2 || self.duration.is_zero() {
            return None;
        }
        if now < self.delay {
            return Some(self.delay);
        }
        let elapsed = now.saturating_sub(self.delay);
        match self.repeat {
            Repeat::Once => {
                if elapsed < self.duration {
                    Some((now + frame_step).min(self.delay + self.duration))
                } else {
                    None
                }
            }
            Repeat::Count(count) => {
                let total = self.duration.saturating_mul(count);
                if elapsed < total {
                    Some((now + frame_step).min(self.delay + total))
                } else {
                    None
                }
            }
            Repeat::Infinite => Some(now + frame_step),
        }
    }

    fn progress_at(&self, now: Duration) -> Option<f32> {
        if now < self.delay {
            return Some(0.0);
        }
        let elapsed = now.saturating_sub(self.delay).as_secs_f64();
        let dur = self.duration.as_secs_f64();
        if dur <= 0.0 {
            return None;
        }
        let cycles = elapsed / dur;
        let (cycle_idx, mut frac) = match self.repeat {
            Repeat::Once => {
                if cycles >= 1.0 {
                    (0u64, 1.0)
                } else {
                    (0u64, cycles as f32)
                }
            }
            Repeat::Count(0) => (0u64, 0.0),
            Repeat::Count(n) => {
                let max = f64::from(n);
                if cycles >= max {
                    (u64::from(n - 1), 1.0)
                } else {
                    (cycles.floor() as u64, cycles.fract() as f32)
                }
            }
            Repeat::Infinite => (cycles.floor() as u64, cycles.fract() as f32),
        };
        if self.alternate && cycle_idx % 2 == 1 {
            frac = 1.0 - frac;
        }
        Some(frac.clamp(0.0, 1.0))
    }
}

fn sample_keyframes(keyframes: &[Keyframe], progress: f32) -> KeyframeValue {
    if keyframes.len() == 1 || progress <= keyframes[0].progress {
        return keyframes[0].value;
    }
    for pair in keyframes.windows(2) {
        let a = &pair[0];
        let b = &pair[1];
        if progress <= b.progress {
            let span = (b.progress - a.progress).max(1e-6);
            let local = ((progress - a.progress) / span).clamp(0.0, 1.0);
            let eased = a.easing.apply(local);
            return a.value.lerp(b.value, eased);
        }
    }
    keyframes[keyframes.len() - 1].value
}
