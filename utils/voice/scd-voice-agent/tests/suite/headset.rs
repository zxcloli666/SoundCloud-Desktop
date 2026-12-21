use crate::common;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::NOW;
use common::rig::{HOTKEY, Plan, Rig, eventually, rig};
use scd_media_keys::{HeadsetHook, HeadsetKey, Replay};
use serde_json::{Value, json};

struct Keys {
    hook: Arc<dyn HeadsetHook>,
    replay: Replay,
    replayed: Arc<Mutex<Vec<HeadsetKey>>>,
}

impl Keys {
    fn press(&self, key: HeadsetKey) -> bool {
        self.hook.key(key, &self.replay)
    }

    fn replayed(&self) -> Vec<HeadsetKey> {
        self.replayed.lock().unwrap().clone()
    }
}

fn settle(what: &str, mut check: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(15);
    while !check() {
        assert!(Instant::now() < until, "never happened: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

async fn ready(headset: &str) -> (Rig, Keys) {
    let rig = rig(Plan::default());
    let patch = json!({"enabled": true, "activation": {"hotkey": HOTKEY, "headset": headset}});
    rig.call("voice.patch", patch).await.unwrap();
    eventually("the engine has the config", || {
        rig.slice("voice.activation")["hotkey"] != Value::Null
    })
    .await;
    let replayed = Arc::new(Mutex::new(Vec::new()));
    let sink = replayed.clone();
    let keys = Keys {
        hook: rig.hook.lock().unwrap().clone().unwrap(),
        replay: Arc::new(move |key| sink.lock().unwrap().push(key)),
        replayed,
    };
    tokio::time::pause();
    (rig, keys)
}

fn quiet(rig: &Rig) -> bool {
    rig.slice("voice.state")["error"] == Value::Null
}

async fn wait(ms: u64) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_lone_press_is_held_and_replayed_after_the_window() {
    let (rig, keys) = ready("double").await;
    assert!(keys.press(HeadsetKey::Toggle));
    wait(500).await;
    assert!(keys.replayed().is_empty());
    wait(20).await;
    assert_eq!(keys.replayed(), vec![HeadsetKey::Toggle]);
    assert!(quiet(&rig));
}

#[tokio::test(flavor = "current_thread")]
async fn a_double_press_starts_the_voice_and_is_not_replayed() {
    let (rig, keys) = ready("double").await;
    assert!(keys.press(HeadsetKey::Toggle));
    wait(300).await;
    assert!(keys.press(HeadsetKey::Play));
    wait(1000).await;
    assert!(keys.replayed().is_empty());
    settle("the engine got the start", || {
        rig.slice("voice.state")["error"]["code"] == "no_models"
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_triple_gesture_replays_what_did_not_make_three() {
    let (rig, keys) = ready("triple").await;
    assert!(keys.press(HeadsetKey::Toggle));
    wait(200).await;
    assert!(keys.press(HeadsetKey::Toggle));
    wait(600).await;
    assert_eq!(
        keys.replayed(),
        vec![HeadsetKey::Toggle, HeadsetKey::Toggle]
    );
    assert!(quiet(&rig));
}

#[tokio::test(flavor = "current_thread")]
async fn skip_keys_call_the_voice_only_when_bound_to_them() {
    let (rig, keys) = ready("next").await;
    assert!(!keys.press(HeadsetKey::Previous));
    assert!(quiet(&rig));
    assert!(keys.press(HeadsetKey::Next));
    settle("the engine got the start", || {
        rig.slice("voice.state")["error"]["code"] == "no_models"
    });
}

#[tokio::test(flavor = "current_thread")]
async fn without_a_binding_every_key_passes_through() {
    let (_rig, keys) = ready("off").await;
    assert!(!keys.press(HeadsetKey::Toggle));
    assert!(!keys.press(HeadsetKey::Next));
    assert!(!keys.press(HeadsetKey::Previous));
}

#[tokio::test(flavor = "current_thread")]
async fn learning_swallows_the_keys_binds_a_gesture_and_ends_at_the_deadline() {
    let (rig, keys) = ready("off").await;
    rig.call("voice.headset_learn", json!(null)).await.unwrap();
    let learn = rig.slice("voice.activation")["headset_learn"].clone();
    assert_eq!(learn["until"], NOW + 20_000);
    assert_eq!(learn["saw"], Value::Null);

    assert!(keys.press(HeadsetKey::Toggle));
    wait(520).await;
    assert_eq!(
        rig.slice("voice.activation")["headset_learn"]["saw"],
        "single"
    );
    assert!(keys.replayed().is_empty());

    assert!(keys.press(HeadsetKey::Toggle));
    wait(200).await;
    assert!(keys.press(HeadsetKey::Toggle));
    wait(520).await;
    let activation = rig.slice("voice.activation");
    assert_eq!(activation["headset_learn"], Value::Null);
    assert_eq!(activation["headset_bound"], "double");
    assert_eq!(rig.slice("voice.config")["activation"]["headset"], "double");

    rig.call("voice.headset_learn", json!(null)).await.unwrap();
    assert!(keys.press(HeadsetKey::Next));
    assert_eq!(rig.slice("voice.config")["activation"]["headset"], "next");
    assert_eq!(rig.slice("voice.activation")["headset_bound"], "next");

    rig.call("voice.headset_learn", json!(null)).await.unwrap();
    assert_ne!(rig.slice("voice.activation")["headset_learn"], Value::Null);
    wait(19_900).await;
    assert_ne!(rig.slice("voice.activation")["headset_learn"], Value::Null);
    wait(200).await;
    assert_eq!(rig.slice("voice.activation")["headset_learn"], Value::Null);
    assert!(!keys.press(HeadsetKey::Previous));

    rig.call("voice.headset_learn", json!(null)).await.unwrap();
    rig.call("voice.headset_learn_stop", json!(null))
        .await
        .unwrap();
    assert_eq!(rig.slice("voice.activation")["headsetLearn"], Value::Null);
}
