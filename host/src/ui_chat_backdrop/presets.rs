use scd_themes::look::ResolvedScheme;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum BackdropTone {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct BackdropLuminance {
    pub mean: f64,
    pub low: f64,
    pub high: f64,
}

impl Default for BackdropLuminance {
    fn default() -> Self {
        UNKNOWN_LIGHT
    }
}

pub const UNKNOWN_LIGHT: BackdropLuminance = BackdropLuminance {
    mean: 0.5,
    low: 0.0,
    high: 1.0,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct BackdropPresetView {
    pub id: String,
    pub tone: BackdropTone,
    pub light: BackdropLuminance,
}

pub(crate) struct PresetEntry {
    pub id: &'static str,
    pub tone: BackdropTone,
    pub light: BackdropLuminance,
}

pub(crate) const PRESETS: &[PresetEntry] = &[
    PresetEntry {
        id: "aurora",
        tone: BackdropTone::Dark,
        light: BackdropLuminance {
            mean: 0.0249,
            low: 0.0062,
            high: 0.0511,
        },
    },
    PresetEntry {
        id: "vinyl",
        tone: BackdropTone::Dark,
        light: BackdropLuminance {
            mean: 0.0236,
            low: 0.0023,
            high: 0.0695,
        },
    },
    PresetEntry {
        id: "sunset-clouds",
        tone: BackdropTone::Dark,
        light: BackdropLuminance {
            mean: 0.0402,
            low: 0.0057,
            high: 0.097,
        },
    },
    PresetEntry {
        id: "ocean-rays",
        tone: BackdropTone::Dark,
        light: BackdropLuminance {
            mean: 0.039,
            low: 0.0055,
            high: 0.0994,
        },
    },
    PresetEntry {
        id: "dunes",
        tone: BackdropTone::Dark,
        light: BackdropLuminance {
            mean: 0.0558,
            low: 0.0069,
            high: 0.1257,
        },
    },
    PresetEntry {
        id: "misty-forest",
        tone: BackdropTone::Dark,
        light: BackdropLuminance {
            mean: 0.102,
            low: 0.0064,
            high: 0.3028,
        },
    },
    PresetEntry {
        id: "snow-lamp",
        tone: BackdropTone::Dark,
        light: BackdropLuminance {
            mean: 0.0334,
            low: 0.0037,
            high: 0.0716,
        },
    },
    PresetEntry {
        id: "satin",
        tone: BackdropTone::Dark,
        light: BackdropLuminance {
            mean: 0.0272,
            low: 0.0036,
            high: 0.0655,
        },
    },
    PresetEntry {
        id: "paper",
        tone: BackdropTone::Light,
        light: BackdropLuminance {
            mean: 0.6765,
            low: 0.5946,
            high: 0.7354,
        },
    },
    PresetEntry {
        id: "peach-clouds",
        tone: BackdropTone::Light,
        light: BackdropLuminance {
            mean: 0.6925,
            low: 0.564,
            high: 0.8181,
        },
    },
    PresetEntry {
        id: "pastel-lake",
        tone: BackdropTone::Light,
        light: BackdropLuminance {
            mean: 0.6232,
            low: 0.4518,
            high: 0.7748,
        },
    },
    PresetEntry {
        id: "watercolor",
        tone: BackdropTone::Light,
        light: BackdropLuminance {
            mean: 0.8116,
            low: 0.7457,
            high: 0.8641,
        },
    },
    PresetEntry {
        id: "candy-sky",
        tone: BackdropTone::Light,
        light: BackdropLuminance {
            mean: 0.8355,
            low: 0.7511,
            high: 0.9158,
        },
    },
];

pub(crate) fn preset_of(id: &str) -> Option<&'static PresetEntry> {
    PRESETS.iter().find(|entry| entry.id == id)
}

pub(crate) fn ordered_presets(scheme: ResolvedScheme) -> Vec<BackdropPresetView> {
    let first = match scheme {
        ResolvedScheme::White => BackdropTone::Light,
        ResolvedScheme::Dark => BackdropTone::Dark,
    };
    PRESETS
        .iter()
        .filter(|entry| entry.tone == first)
        .chain(PRESETS.iter().filter(|entry| entry.tone != first))
        .map(|entry| BackdropPresetView {
            id: entry.id.to_owned(),
            tone: entry.tone,
            light: entry.light,
        })
        .collect()
}
