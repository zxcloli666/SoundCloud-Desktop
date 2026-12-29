use sc_player::{PITCH_MAX, PITCH_MIN, PitchMode, PlayerNow, RATE_DEFAULT, RATE_MAX, RATE_MIN};
use sc_settings::{EQ_MAX_GAIN, EQ_MIN_GAIN};
use sc_sound_app::{Equalizer, Fx, format_gain, format_pitch, format_rate};
use serde::Serialize;
use ts_rs::TS;

pub const UI_SOUND_KEY: &str = "ui.sound";

const RATE_STEP: f64 = 0.01;
const PITCH_STEP: f64 = 0.5;
const SPEED_PRESETS: [f64; 6] = [0.75, 0.9, 1.0, 1.1, 1.25, 1.5];
const SLEEP_MINUTES: [u32; 4] = [15, 30, 45, 60];
const NEAR: f64 = 0.001;

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SoundPanelView {
    pub gains: Vec<String>,
    pub gain_top: String,
    pub gain_bottom: String,
    pub preamp: String,
    pub fx: SoundFxTexts,
    pub rate: SoundKnob,
    pub speed_presets: Vec<SpeedPreset>,
    pub pitch: SoundKnob,
    pub pitch_auto: bool,
    pub sleep_minutes: Vec<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SpeedPreset {
    pub rate: f64,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SoundFxTexts {
    pub reverb: String,
    pub room: String,
    pub warmth: String,
    pub eight_d_hz: String,
    pub bass_db: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SoundKnob {
    pub value: f64,
    pub text: String,
    pub changed: bool,
    pub rest: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

pub(crate) fn build(eq: &Equalizer, fx: &Fx, now: &PlayerNow) -> SoundPanelView {
    let manual = now.pitch_mode == PitchMode::Manual;
    let auto_preamp = sc_audio::eq::auto_preamp(&eq.gains);
    SoundPanelView {
        gains: eq.gains.iter().map(|gain| format_gain(*gain)).collect(),
        gain_top: format_gain(EQ_MAX_GAIN),
        gain_bottom: format_gain(EQ_MIN_GAIN),
        preamp: format_gain(eq.preamp.unwrap_or(auto_preamp)),
        fx: SoundFxTexts {
            reverb: percent(fx.reverb),
            room: percent(fx.room),
            warmth: percent(fx.warmth),
            eight_d_hz: format!("{:.2}", fx.eight_d_hz),
            bass_db: format_gain(fx.bass_db),
        },
        rate: SoundKnob {
            value: now.rate,
            text: format_rate(now.rate),
            changed: (now.rate - RATE_DEFAULT).abs() >= NEAR,
            rest: RATE_DEFAULT,
            min: RATE_MIN,
            max: RATE_MAX,
            step: RATE_STEP,
        },
        speed_presets: SPEED_PRESETS
            .into_iter()
            .map(|rate| SpeedPreset {
                rate,
                text: format_rate(rate),
            })
            .collect(),
        pitch: SoundKnob {
            value: now.pitch_effective,
            text: format_pitch(now.pitch_effective),
            changed: manual && now.pitch.abs() >= NEAR,
            rest: 0.0,
            min: PITCH_MIN,
            max: PITCH_MAX,
            step: PITCH_STEP,
        },
        pitch_auto: !manual,
        sleep_minutes: SLEEP_MINUTES.to_vec(),
    }
}

fn percent(value: f64) -> String {
    format!("{}%", (value * 100.0).round())
}
