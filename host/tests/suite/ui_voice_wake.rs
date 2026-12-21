use crate::common;

use common::eventually;
use sc_app::Store;
use scd_host::UI_VOICE_ACTIVATION_KEY;
use scd_voice_agent::VoiceHandle;
use serde_json::{Value, json};

async fn wait_slice(store: &Store, key: &'static str, check: impl Fn(&Value) -> bool) -> Value {
    eventually(key, || {
        let store = store.clone();
        let ok = store.get(key).is_some_and(|v| check(&v.value));
        async move { ok }
    })
    .await;
    store.get(key).unwrap().value.as_ref().clone()
}

#[tokio::test]
async fn ui_voice_settings_activation_projects_wake_fields_and_false_warning() {
    let fixture = common::start().await;
    let app = fixture.host.app();
    let store = app.store();
    fixture.host.set_surface("main", true);

    app.dispatch(
        "voice.patch",
        json!({
            "activation": {
                "wake": { "on": true, "sensitivity": 0.75 }
            },
            "echo": "off"
        }),
    )
    .await
    .unwrap();

    let voice = app.state::<VoiceHandle>();
    voice.mark_wake(true);
    voice.mark_wake(false);
    voice.mark_wake(false);
    voice.mark_wake(false);

    let act = wait_slice(store, UI_VOICE_ACTIVATION_KEY, |v| {
        v["wake_on"] == true && v["wake_false_today"] == 3
    })
    .await;

    assert_eq!(act["wake_on"], true);
    assert_eq!(act["wake_sensitivity"], 0.75);
    assert_eq!(act["echo_off"], true);
    assert_eq!(act["wake_false_today"], 3);
    assert_eq!(act["wake_false_warn"], true);
    assert_eq!(act["wake_hours"][23]["ok_pct"], 25);
    assert_eq!(act["wake_hours"][23]["bad_pct"], 75);
}
