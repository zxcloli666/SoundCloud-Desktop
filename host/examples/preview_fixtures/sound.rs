use serde_json::{Value, json};

pub fn seed_rpcs() -> Vec<(&'static str, Value)> {
    let Ok(section) = std::env::var("SCD_PREVIEW_SOUND") else {
        return Vec::new();
    };
    let section = section.trim().to_owned();
    if section.is_empty() {
        return Vec::new();
    }
    vec![
        ("sound.select_effect", json!({ "preset": "slowedReverb" })),
        ("sleep.start", json!({ "minutes": 30 })),
        ("player.ab_cycle", json!({ "pos": 52.0 })),
        ("player.ab_cycle", json!({ "pos": 71.0 })),
        ("ui.set_sound_open", json!({ "open": true })),
        ("ui.open_sound_section", json!({ "section": section })),
    ]
}
