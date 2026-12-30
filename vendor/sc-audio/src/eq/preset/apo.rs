use biquad::{Coefficients, Type};

use super::super::curve::{CURVE_RATE, design};
use super::{Preset, default_q, number};

const SKIPPED_CHARS: usize = 60;

enum Line {
    Filter(Coefficients<f64>),
    Off,
    Unsupported,
}

pub(super) fn read_apo(text: &str) -> Preset {
    let mut preset = Preset::default();
    let mut first_channel = true;

    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let is_eq = key == "preamp" || key == "graphiceq" || key.starts_with("filter");
        if key == "channel" {
            first_channel = value
                .split_whitespace()
                .any(|channel| matches!(channel.to_ascii_lowercase().as_str(), "all" | "l" | "1"));
            continue;
        }
        if !is_eq {
            continue;
        }
        let skip = || line.chars().take(SKIPPED_CHARS).collect::<String>();
        if !first_channel {
            if key != "preamp" {
                preset.skipped.push(skip());
            }
            continue;
        }
        if key == "preamp" {
            match value.split_whitespace().next().and_then(number) {
                Some(gain) => preset.preamp = Some(preset.preamp.unwrap_or(0.0) + gain),
                None => preset.skipped.push(skip()),
            }
        } else if key == "graphiceq" {
            preset.graphics.push(graphic_points(value));
        } else {
            match filter(value) {
                Line::Filter(coefficients) => preset.filters.push(coefficients),
                Line::Off => {}
                Line::Unsupported => preset.skipped.push(skip()),
            }
        }
    }
    preset
}

fn filter(value: &str) -> Line {
    let tokens: Vec<&str> = value.split_whitespace().collect();
    if tokens.first().map(|state| state.eq_ignore_ascii_case("on")) != Some(true) {
        return Line::Off;
    }
    let Some(kind) = tokens.get(1).map(|kind| kind.to_ascii_uppercase()) else {
        return Line::Off;
    };

    let mut frequency = None;
    let mut gain = None;
    let mut q = None;
    let mut index = 2;
    while index < tokens.len() {
        let key = tokens[index].to_ascii_lowercase();
        let next = tokens.get(index + 1).copied().and_then(number);
        match key.as_str() {
            "fc" => {
                let scale = match tokens.get(index + 2) {
                    Some(unit) if unit.eq_ignore_ascii_case("khz") => 1000.0,
                    _ => 1.0,
                };
                frequency = next.map(|value| value * scale);
            }
            "gain" => gain = next,
            "q" => q = next,
            "bw" => {
                let octaves = tokens.get(index + 2).copied().and_then(number);
                q = octaves.map(|octaves| {
                    let width = 2f64.powf(octaves);
                    width.sqrt() / (width - 1.0)
                });
            }
            _ => {}
        }
        index += 1;
    }

    let Some(frequency) = frequency.filter(|&frequency| frequency > 0.0) else {
        return Line::Unsupported;
    };
    let Some(gain) = gain else {
        return Line::Unsupported;
    };
    let shape = match kind.as_str() {
        "PK" | "PEQ" => Type::PeakingEQ(gain),
        "LS" | "LSC" | "LSQ" => Type::LowShelf(gain),
        "HS" | "HSC" | "HSQ" => Type::HighShelf(gain),
        _ => return Line::Unsupported,
    };
    let q = q.filter(|&q| q > 0.0).unwrap_or(default_q(&shape));
    match design(shape, frequency, q, CURVE_RATE) {
        Some(coefficients) => Line::Filter(coefficients),
        None => Line::Unsupported,
    }
}

fn graphic_points(value: &str) -> Vec<(f64, f64)> {
    let mut points: Vec<(f64, f64)> = value
        .split(';')
        .filter_map(|pair| {
            let mut parts = pair.split_whitespace();
            let frequency = parts.next().and_then(number)?;
            let gain = parts.next().and_then(number)?;
            (frequency > 0.0).then_some((frequency, gain))
        })
        .collect();
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    points
}
