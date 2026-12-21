use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_SCENE_DECK_KEY: &str = "ui.scene_deck";
pub const UI_SCENE_GLOW_KEY: &str = "ui.scene_glow";
pub const UI_SCENE_AMBIENT_KEY: &str = "ui.scene_ambient";
pub const UI_SCENE_MOMENTS_KEY: &str = "ui.scene_moments";

pub(crate) const DEFAULT_A: &str = "var(--color-accent)";
pub(crate) const DEFAULT_B: &str = "rgb(var(--info))";
pub(crate) const DEFAULT_C: &str = "var(--color-accent-hover)";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DeckSceneMotion {
    pub long_side: u32,
    pub frame_ms: f64,
    pub max_step_ms: f64,
    pub blend_ms: f64,
    pub accent_gap_ms: f64,
    pub scroll_settle_ms: u32,
    pub speeds_up: [f64; 4],
    pub speeds_down: [f64; 4],
    pub bass_bins: u32,
    pub bass_gain: f64,
    pub energy_gain: f64,
    pub pulse_gain: f64,
    pub accent_bass_min: f64,
    pub accent_pulse_min: f64,
    pub accent_kick_base: f64,
    pub accent_kick_pulse: f64,
    pub contour_attack_ms: f64,
    pub contour_decay_ms: f64,
    pub phase_base: f64,
    pub phase_blend: f64,
    pub scale_bass_floor: f64,
    pub scale_energy: f64,
    pub scale_bass: f64,
    pub scale_pulse: f64,
    pub contour_base: f64,
    pub contour_idle_gain: f64,
    pub contour_live_gain: f64,
    pub contour_energy: f64,
    pub contour_bass: f64,
    pub contour_pulse: f64,
    pub contour_floor: f64,
    pub contour_span: f64,
}

impl Default for DeckSceneMotion {
    fn default() -> Self {
        Self {
            long_side: 420,
            frame_ms: 31.0,
            max_step_ms: 100.0,
            blend_ms: 420.0,
            accent_gap_ms: 78.0,
            scroll_settle_ms: 110,
            speeds_up: [52.0, 24.0, 22.0, 52.0],
            speeds_down: [128.0, 88.0, 74.0, 128.0],
            bass_bins: 8,
            bass_gain: 3.7,
            energy_gain: 2.0,
            pulse_gain: 3.8,
            accent_bass_min: 0.18,
            accent_pulse_min: 0.06,
            accent_kick_base: 0.28,
            accent_kick_pulse: 0.62,
            contour_attack_ms: 26.0,
            contour_decay_ms: 115.0,
            phase_base: 0.72,
            phase_blend: 0.28,
            scale_bass_floor: 0.04,
            scale_energy: 0.13,
            scale_bass: 0.53,
            scale_pulse: 0.30,
            contour_base: 0.65,
            contour_idle_gain: 0.15,
            contour_live_gain: 0.35,
            contour_energy: 0.58,
            contour_bass: 0.28,
            contour_pulse: 0.38,
            contour_floor: 0.055,
            contour_span: 0.6,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DeckSceneView {
    pub live: bool,
    pub animate: bool,
    pub key: Option<String>,
    pub colors: Option<[[u8; 3]; 4]>,
    pub css_a: Option<String>,
    pub css_b: Option<String>,
    pub motion: DeckSceneMotion,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct GlowSceneView {
    pub live: bool,
    pub animate: bool,
    pub drift: bool,
    pub a: String,
    pub b: String,
    pub c: String,
    pub cover_tint: bool,
    pub cover_a: Option<String>,
    pub cover_b: Option<String>,
}

impl Default for GlowSceneView {
    fn default() -> Self {
        Self {
            live: true,
            animate: true,
            drift: true,
            a: DEFAULT_A.to_owned(),
            b: DEFAULT_B.to_owned(),
            c: DEFAULT_C.to_owned(),
            cover_tint: false,
            cover_a: None,
            cover_b: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct AmbientSceneView {
    pub live: bool,
    pub animate: bool,
    pub cover_raw: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct MomentsSceneView {
    pub live: bool,
    pub animate: bool,
    pub cover_raw: Option<String>,
    pub primary: String,
    pub secondary: String,
}

impl Default for MomentsSceneView {
    fn default() -> Self {
        Self {
            live: true,
            animate: true,
            cover_raw: None,
            primary: DEFAULT_A.to_owned(),
            secondary: DEFAULT_B.to_owned(),
        }
    }
}
