mod apo;
mod peace;

use biquad::{Coefficients, Q_BUTTERWORTH_F64, Type};

use super::curve::{self, magnitude_db, response_db, round_tenth};
use crate::types::{EQ_BANDS, EQ_FREQS, EQ_PREAMP_MAX_DB, EQ_PREAMP_MIN_DB, EQ_Q};

const GRAPHIC_STEP: f64 = 1.0563;

#[derive(serde::Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum EqFormat {
    Apo,
    Graphic,
}

#[derive(serde::Serialize, Debug)]
#[serde(rename_all = "snake_case")]
pub struct EqImport {
    pub gains: [f64; EQ_BANDS],
    pub preamp: Option<f64>,
    pub used: usize,
    pub skipped: Vec<String>,
    pub deviation: f64,
}

#[derive(Default)]
pub(super) struct Preset {
    pub(super) filters: Vec<Coefficients<f64>>,
    pub(super) graphics: Vec<Vec<(f64, f64)>>,
    pub(super) preamp: Option<f64>,
    pub(super) skipped: Vec<String>,
}

pub fn decode(bytes: &[u8]) -> String {
    match bytes {
        [0xFF, 0xFE, rest @ ..] => {
            let units: Vec<u16> = rest
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_le_bytes(*pair))
                .collect();
            String::from_utf16_lossy(&units)
        }
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

pub fn import(text: &str) -> Result<EqImport, String> {
    let is_peace = text
        .lines()
        .any(|line| line.trim().eq_ignore_ascii_case("[frequencies]"));
    let mut preset = if is_peace {
        peace::read_peace(text)
    } else {
        apo::read_apo(text)
    };

    preset.graphics.retain(|points| !points.is_empty());
    if preset.filters.is_empty() && preset.graphics.is_empty() {
        return Err("no_filters".into());
    }

    let target: Vec<f64> = curve::grid()
        .into_iter()
        .map(|frequency| {
            let parametric: f64 = preset
                .filters
                .iter()
                .map(|filter| magnitude_db(filter, frequency))
                .sum();
            let graphic: f64 = preset
                .graphics
                .iter()
                .map(|points| interpolate(points, frequency))
                .sum();
            parametric + graphic
        })
        .collect();
    let level = if preset.graphics.is_empty() {
        0.0
    } else {
        round_tenth(median(&target))
    };
    let shape: Vec<f64> = target.iter().map(|value| value - level).collect();
    let fit = curve::fit(&shape);
    let preamp = match preset.preamp {
        Some(gain) => Some(gain + level),
        None => (level < 0.0).then_some(level),
    }
    .map(|gain| round_tenth(gain.clamp(EQ_PREAMP_MIN_DB, EQ_PREAMP_MAX_DB)));

    Ok(EqImport {
        gains: fit.gains,
        preamp,
        used: preset.filters.len() + preset.graphics.len(),
        skipped: preset.skipped,
        deviation: fit.deviation,
    })
}

pub fn export(gains: &[f64; EQ_BANDS], preamp: f64, format: EqFormat) -> String {
    match format {
        EqFormat::Apo => {
            let mut text = format!("Preamp: {preamp:.1} dB\n");
            for band in 0..EQ_BANDS {
                let (kind, q) = if band == 0 {
                    ("LSC", Q_BUTTERWORTH_F64)
                } else if band == EQ_BANDS - 1 {
                    ("HSC", Q_BUTTERWORTH_F64)
                } else {
                    ("PK", EQ_Q)
                };
                text.push_str(&format!(
                    "Filter {}: ON {kind} Fc {} Hz Gain {:.1} dB Q {q:.2}\n",
                    band + 1,
                    EQ_FREQS[band],
                    gains[band],
                ));
            }
            text
        }
        EqFormat::Graphic => {
            let points: Vec<String> = graphic_frequencies()
                .into_iter()
                .map(|frequency| {
                    let gain = round_tenth(response_db(gains, frequency) + preamp);
                    format!("{frequency} {gain:.1}")
                })
                .collect();
            format!("GraphicEQ: {}\n", points.join("; "))
        }
    }
}

fn graphic_frequencies() -> Vec<f64> {
    let mut frequencies: Vec<f64> = (0..)
        .map(|step| (20.0 * GRAPHIC_STEP.powi(step)).round())
        .take_while(|&frequency| frequency <= 20_000.0)
        .collect();
    frequencies.dedup();
    frequencies
}

pub(super) fn number(token: &str) -> Option<f64> {
    let token = token.replace(',', ".").to_ascii_lowercase();
    let (digits, scale) = if let Some(digits) = token.strip_suffix("khz") {
        (digits, 1000.0)
    } else {
        let digits = token
            .strip_suffix("hz")
            .or_else(|| token.strip_suffix("db"))
            .unwrap_or(&token);
        (digits, 1.0)
    };
    digits
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .map(|value| value * scale)
}

pub(super) fn default_q(shape: &Type<f64>) -> f64 {
    if matches!(shape, Type::PeakingEQ(_)) {
        EQ_Q
    } else {
        Q_BUTTERWORTH_F64
    }
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted[sorted.len() / 2]
}

fn interpolate(points: &[(f64, f64)], frequency: f64) -> f64 {
    let after = points.partition_point(|&(at, _)| at < frequency);
    if after == 0 {
        return points[0].1;
    }
    if after == points.len() {
        return points[points.len() - 1].1;
    }
    let (low_frequency, low_gain) = points[after - 1];
    let (high_frequency, high_gain) = points[after];
    let position = (frequency / low_frequency).ln() / (high_frequency / low_frequency).ln();
    low_gain + (high_gain - low_gain) * position
}

#[cfg(test)]
mod tests;
