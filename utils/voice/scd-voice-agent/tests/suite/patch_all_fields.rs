use crate::common;

use common::start;
use sc_settings::Language;
use scd_voice_agent::{VoiceEchoMode, VoiceListenMode};
use serde_json::json;

#[tokio::test]
async fn voice_patch_updates_clamps_and_persists_all_settings_fields() {
    let dir = tempfile::tempdir().unwrap();
    let started = start(dir.path(), Language::Ru);
    started.voice.flush().await.unwrap();

    let before = started.slice("voice.config");
    assert_eq!(before["activation"]["hold"], true);
    assert_eq!(before["activation"]["wake"]["on"], false);
    assert_eq!(before["activation"]["wake"]["sensitivity"], 0.5);
    assert_eq!(before["listen"]["mode"], "chosen");
    assert_eq!(before["speak"]["server"], false);
    assert_eq!(before["echo"], "auto");
    assert_eq!(before["follow"], json!({ "after": 5.0, "talk": 20.0 }));

    started
        .app
        .dispatch(
            "voice.patch",
            json!({
                "activation": {
                    "hold": false,
                    "wake": { "on": true, "sensitivity": 0.75 }
                },
                "listen": { "mode": "everywhere" },
                "speak": { "server": true },
                "echo": "off",
                "follow": { "after": 10.0, "talk": 40.0 }
            }),
        )
        .await
        .unwrap();

    let patched = started.slice("voice.config");
    assert_eq!(patched["activation"]["hold"], false);
    assert_eq!(patched["activation"]["wake"]["on"], true);
    assert_eq!(patched["activation"]["wake"]["sensitivity"], 0.75);
    assert_eq!(patched["listen"]["mode"], "everywhere");
    assert_eq!(patched["speak"]["server"], true);
    assert_eq!(patched["echo"], "off");
    assert_eq!(patched["follow"], json!({ "after": 10.0, "talk": 40.0 }));

    let cfg = started.voice.config();
    assert!(!cfg.activation.hold);
    assert!(cfg.activation.wake.on);
    assert_eq!(cfg.activation.wake.sensitivity, 0.75);
    assert_eq!(cfg.listen.mode, VoiceListenMode::Everywhere);
    assert!(cfg.speak.server);
    assert_eq!(cfg.echo, VoiceEchoMode::Off);
    assert_eq!(cfg.follow.after, 10.0);
    assert_eq!(cfg.follow.talk, 40.0);

    started
        .app
        .dispatch(
            "voice.patch",
            json!({
                "activation": { "wake": { "sensitivity": 4.2 } },
                "listen": { "mode": "where_i_speak" },
                "echo": "on",
                "follow": { "after": -3.0, "talk": 999.0 }
            }),
        )
        .await
        .unwrap();

    let clamped = started.slice("voice.config");
    assert_eq!(clamped["activation"]["wake"]["sensitivity"], 1.0);
    assert_eq!(clamped["listen"]["mode"], "where_i_speak");
    assert_eq!(clamped["echo"], "on");
    assert_eq!(clamped["follow"], json!({ "after": 0.0, "talk": 120.0 }));

    started.voice.flush().await.unwrap();
    drop(started);

    let reloaded = start(dir.path(), Language::Ru);
    let view = reloaded.slice("voice.config");
    assert_eq!(view["activation"]["hold"], false);
    assert_eq!(view["activation"]["wake"]["on"], true);
    assert_eq!(view["activation"]["wake"]["sensitivity"], 1.0);
    assert_eq!(view["listen"]["mode"], "where_i_speak");
    assert_eq!(view["speak"]["server"], true);
    assert_eq!(view["echo"], "on");
    assert_eq!(view["follow"], json!({ "after": 0.0, "talk": 120.0 }));
}
