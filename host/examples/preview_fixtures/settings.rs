use serde_json::{Value, json};

pub fn seed_rpcs() -> Vec<(&'static str, Value)> {
    let mut calls = vec![
        (
            "settings.patch",
            json!({
                "crossfadeSec": 4,
                "crossfadeCurve": "equal_power",
                "blockedKeywords": ["nightcore", "sped up", "8d audio", "type beat"]
            }),
        ),
        (
            "settings.desktop_patch",
            json!({
                "globalHotkeysEnabled": true,
                "customCss": "[data-ui=\"card\"] {\n  border-radius: 16px;\n}\n"
            }),
        ),
        ("sound.set_eq_enabled", json!({ "on": true })),
        ("sound.apply_eq_preset", json!({ "id": "bassBoost" })),
        ("sound.save_eq_preset", json!({ "name": "Late Night" })),
    ];

    for i in 1..=25 {
        calls.push((
            "library.block",
            json!({
                "entry": {
                    "kind": "user",
                    "id": format!("{}", 7000 + i),
                    "name": format!("Blocked Artist #{i}"),
                    "avatarUrl": "https://i1.sndcdn.com/artworks-acid-rain-t200x200.png",
                    "scUserIds": [format!("{}", 7000 + i)]
                }
            }),
        ));
    }
    calls
}
