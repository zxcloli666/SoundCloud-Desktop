use biquad::Type;

use super::super::curve::{CURVE_RATE, design};
use super::{Preset, default_q, number};

pub(super) fn read_peace(text: &str) -> Preset {
    let mut entries: Vec<(String, String, &str, &str)> = Vec::new();
    let mut section = String::new();
    for line in text.lines().map(str::trim) {
        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            section = name.trim().to_ascii_lowercase();
        } else if let Some((key, value)) = line.split_once('=') {
            entries.push((
                section.clone(),
                key.trim().to_ascii_lowercase(),
                value.trim(),
                line,
            ));
        }
    }
    let get = |section: &str, key: &str| {
        entries
            .iter()
            .find(|(entry_section, entry_key, _, _)| entry_section == section && entry_key == key)
            .map(|&(_, _, value, line)| (value, line))
    };

    let mut preset = Preset::default();
    if let Some((value, line)) = get("general", "preamp") {
        match number(value) {
            Some(gain) => preset.preamp = Some(gain),
            None => preset.skipped.push(line.to_string()),
        }
    }
    let graphic = get("general", "graphiceq").is_some_and(|(value, _)| value == "1");
    let mut points = Vec::new();
    for band in 1.. {
        let Some(frequency) = get("frequencies", &format!("frequency{band}"))
            .and_then(|(value, _)| number(value))
            .filter(|&frequency| frequency > 0.0)
        else {
            break;
        };
        let gain = match get("gains", &format!("gain{band}")) {
            None => 0.0,
            Some((value, line)) => match number(value) {
                Some(gain) => gain,
                None => {
                    preset.skipped.push(line.to_string());
                    continue;
                }
            },
        };
        if graphic {
            points.push((frequency, gain));
            continue;
        }
        let kind = get("filters", &format!("filter{band}"));
        let shape = match kind.map_or("0", |(value, _)| value) {
            "0" => Type::PeakingEQ(gain),
            "4" => Type::LowShelf(gain),
            "5" => Type::HighShelf(gain),
            _ => {
                preset
                    .skipped
                    .extend(kind.map(|(_, line)| line.to_string()));
                continue;
            }
        };
        if gain == 0.0 {
            continue;
        }
        let q = get("qualities", &format!("quality{band}"))
            .and_then(|(value, _)| number(value))
            .filter(|&q| q > 0.0)
            .unwrap_or(default_q(&shape));
        if let Some(coefficients) = design(shape, frequency, q, CURVE_RATE) {
            preset.filters.push(coefficients);
        }
    }
    if graphic {
        preset.graphics.push(points);
    }

    for (section, key, value, line) in &entries {
        let per_speaker = (section == "general" && key.starts_with("preamp") && key != "preamp")
            || (section.starts_with("gains") && section != "gains")
            || (section.starts_with("filters") && section != "filters");
        if per_speaker && number(value) != Some(0.0) {
            preset.skipped.push(line.to_string());
        }
    }
    preset
}
