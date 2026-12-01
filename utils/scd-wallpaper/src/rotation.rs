use std::collections::HashSet;
use std::time::Duration;

use scd_settings::WallpaperRotationOrder;

use crate::types::WallpaperItem;

pub fn pick_next(
    names: &[String],
    current: &str,
    order: WallpaperRotationOrder,
    unit: f64,
) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    let Some(index) = names.iter().position(|n| n == current) else {
        return Some(names[0].clone());
    };
    if names.len() == 1 {
        return Some(current.to_owned());
    }
    let next_index = match order {
        WallpaperRotationOrder::Sequence => (index + 1) % names.len(),
        WallpaperRotationOrder::Shuffle => {
            let span = names.len() - 1;
            let clamped = if unit.is_finite() {
                unit.clamp(0.0, 1.0 - f64::EPSILON)
            } else {
                0.0
            };
            let offset = 1 + ((clamped * span as f64) as usize).min(span - 1);
            (index + offset) % names.len()
        }
    };
    Some(names[next_index].clone())
}

pub fn clean_names(names: &[String], available: &[WallpaperItem]) -> Vec<String> {
    let valid: HashSet<&str> = available.iter().map(|item| item.name.as_str()).collect();
    let mut seen = HashSet::new();
    names
        .iter()
        .filter(|name| valid.contains(name.as_str()) && seen.insert(name.as_str()))
        .cloned()
        .collect()
}

pub fn initial_names(
    existing: &[String],
    current: &str,
    available: &[WallpaperItem],
) -> Vec<String> {
    let kept = clean_names(existing, available);
    if !kept.is_empty() {
        return kept;
    }
    if available.iter().any(|item| item.name == current) {
        vec![current.to_owned()]
    } else {
        Vec::new()
    }
}

pub fn interval_for(minutes: u16) -> Duration {
    Duration::from_secs(u64::from(minutes.max(1)) * 60)
}
