use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

const MIN_SIZE: f64 = 8.0;
const MIN_OPACITY: f64 = 0.2;
const MIN_ZOOM: f64 = 0.5;
const MAX_ZOOM: f64 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ProbeRoot {
    Main,
    Tray,
}

impl ProbeRoot {
    pub fn hooks(self) -> &'static [&'static str] {
        match self {
            Self::Main => &["app", "main", "player", "sidebar"],
            Self::Tray => &["tray"],
        }
    }

    pub fn allows_element(self, name: &str) -> bool {
        name == "html" || name == "body" || self.hooks().contains(&name)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ElementSample {
    pub name: String,
    pub display_none: bool,
    pub visibility_visible: bool,
    pub opacity: f64,
    pub pointer_events_none: bool,
    pub visible_width: f64,
    pub visible_height: f64,
    #[serde(default)]
    #[ts(optional)]
    pub zoom: Option<f64>,
    #[serde(default)]
    #[ts(optional)]
    pub hit_inside: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProbeReport {
    pub root: ProbeRoot,
    pub themed: Vec<ElementSample>,
    pub baseline: Vec<ElementSample>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProbeVerdict {
    pub ok: bool,
    pub failed: Vec<String>,
    pub reverted: bool,
}

pub fn evaluate_probe(report: &ProbeReport) -> Vec<String> {
    let themed = passing(report.root, &report.themed);
    let baseline = passing(report.root, &report.baseline);
    baseline
        .into_iter()
        .filter(|check| !themed.contains(check))
        .collect()
}

fn passing(root: ProbeRoot, samples: &[ElementSample]) -> BTreeSet<String> {
    let mut passed = BTreeSet::new();
    for sample in samples {
        if !root.allows_element(&sample.name) {
            continue;
        }
        let name = &sample.name;
        if !sample.display_none {
            passed.insert(format!("{name}:display"));
        }
        if sample.visibility_visible {
            passed.insert(format!("{name}:visibility"));
        }
        if sample.opacity.is_finite() && sample.opacity >= MIN_OPACITY {
            passed.insert(format!("{name}:opacity"));
        }
        if !sample.pointer_events_none {
            passed.insert(format!("{name}:pointer-events"));
        }
        if sample.visible_width.is_finite()
            && sample.visible_height.is_finite()
            && sample.visible_width >= MIN_SIZE
            && sample.visible_height >= MIN_SIZE
        {
            passed.insert(format!("{name}:rect"));
        }
        if matches!(name.as_str(), "html" | "body" | "app") {
            let zoom = sample
                .zoom
                .filter(|z| z.is_finite() && *z != 0.0)
                .unwrap_or(1.0);
            if (MIN_ZOOM..=MAX_ZOOM).contains(&zoom) {
                passed.insert(format!("{name}:zoom"));
            }
        }
        if matches!(name.as_str(), "main" | "player") && sample.hit_inside == Some(true) {
            passed.insert(format!("{name}:hit"));
        }
    }
    passed
}
