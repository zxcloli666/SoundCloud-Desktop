use crate::common;

use std::sync::Mutex;
use std::time::Duration;

use common::fakes::one_device;
use common::http::{Request, Response, serve};
use common::rig::{HOTKEY, Plan, eventually, rig};
use scd_voice_agent::{
    NAME_MAX, OWN_MAX, Voice, VoiceHandle, WAKE_CONFIRM_MS, WakeConfirm, voice_names,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use voice_audio::{Device, DeviceList, Transport};
use voice_models::{Manifest, Options};

static DEVICES_NOW: Mutex<Option<DeviceList>> = Mutex::new(None);

fn dynamic_listing() -> DeviceList {
    DEVICES_NOW
        .lock()
        .unwrap()
        .clone()
        .unwrap_or_else(one_device)
}

fn body() -> Vec<u8> {
    (0..300_000u32).map(|i| (i % 251) as u8).collect()
}

fn manifest(base: &str, whole: &[u8]) -> (Manifest, Options) {
    let sha: String = Sha256::digest(whole)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let text = json!({"models": [{
        "id": "silero-vad", "version": "1", "kind": "vad", "language": "any", "license": "MIT",
        "unpacked_size": whole.len(), "requires": [],
        "files": [{"path": "vad.bin", "size": whole.len(), "sha256": sha}]
    }]})
    .to_string();
    let options = Options {
        retries: 1,
        backoff: Duration::from_secs(5),
    };
    (Manifest::parse_at(&text, base).unwrap(), options)
}

fn range_from(request: &Request) -> usize {
    request
        .header("range")
        .and_then(|range| {
            range
                .strip_prefix("bytes=")?
                .strip_suffix('-')?
                .parse()
                .ok()
        })
        .unwrap_or(0)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn wake_confirm_marks_false_on_timeout_and_true_on_command() {
    assert_eq!(WAKE_CONFIRM_MS, Duration::from_secs(10));
    let rig = rig(Plan::default());
    let handle = rig.started.app.state::<VoiceHandle>().clone();
    let confirm = WakeConfirm::with_timeout(
        handle,
        rig.started.app.runtime().clone(),
        Duration::from_millis(60),
    );

    confirm.heard();
    assert_eq!(rig.slice("voice.wake")["false_today"], 0);
    assert_eq!(rig.slice("voice.wake")["hours"][23]["ok"], 0);
    assert_eq!(rig.slice("voice.wake")["hours"][23]["bad"], 0);

    eventually("false wake recorded after timeout", || {
        rig.slice("voice.wake")["false_today"] == 1
    })
    .await;
    assert_eq!(rig.slice("voice.wake")["hours"][23]["bad"], 1);
    assert_eq!(rig.slice("voice.wake")["hours"][23]["ok"], 0);

    confirm.heard();
    confirm.confirmed();
    eventually("confirmed wake recorded", || {
        rig.slice("voice.wake")["hours"][23]["ok"] == 1
    })
    .await;
    tokio::time::sleep(Duration::from_millis(120)).await;
    assert_eq!(rig.slice("voice.wake")["false_today"], 1);
    assert_eq!(rig.slice("voice.wake")["hours"][23]["bad"], 1);
    confirm.shutdown();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn wake_names_and_engine_config_names_follow_voice_and_language() {
    let rig = rig(Plan::default());
    assert_eq!(rig.slice("voice.wake")["names"], json!(["Саунд", "Лоля"]));

    rig.call("voice.patch", json!({"language": "en"}))
        .await
        .unwrap();
    eventually("english loli names", || {
        rig.slice("voice.wake")["names"] == json!(["Sound", "Loli"])
    })
    .await;

    rig.call("voice.patch", json!({"speak": {"voice": "moriarty"}}))
        .await
        .unwrap();
    eventually("english moriarty names", || {
        rig.slice("voice.wake")["names"] == json!(["Sound", "Mori", "Moriarty"])
    })
    .await;

    rig.call("voice.patch", json!({"language": "ru"}))
        .await
        .unwrap();
    eventually("russian moriarty names", || {
        rig.slice("voice.wake")["names"] == json!(["Саунд", "Мори", "Мориарти"])
    })
    .await;

    let running = rig.started.app.state::<Voice>().0.clone().unwrap();
    assert_eq!(
        running.link.engine_config().names,
        vec!["Moriarty", "Мориарти", "모리아티"]
    );
    assert_eq!(voice_names("loli"), vec!["Loli", "Лоля", "롤리"]);
    assert_eq!(voice_names("af_heart"), vec!["Heart"]);
    assert_eq!(voice_names("am_michael"), vec!["Michael"]);

    let mori_names = voice_nlu::Names::new(&running.link.engine_config().names);
    let nlu_ru = voice_nlu::parse("Мориарти, поставь на паузу", &mori_names);
    assert_eq!(nlu_ru.len(), 1);
    assert_eq!(nlu_ru[0].intent, voice_nlu::Intent::Pause);

    let loli_names = voice_nlu::Names::new(&voice_names("loli"));
    let nlu_en = voice_nlu::parse("Loli, play Kavinsky", &loli_names);
    assert_eq!(nlu_en.len(), 1);
    assert_eq!(nlu_en[0].intent, voice_nlu::Intent::Play);
    assert!(nlu_en[0].queries.iter().all(|q| !q.text.contains("loli")));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn devices_refresh_works_while_voice_is_off() {
    let mut updated = one_device();
    updated.inputs.push(Device {
        id: "usb-mic".into(),
        name: "Blue Yeti".into(),
        transport: Transport::Usb,
        default: false,
        group: None,
    });
    *DEVICES_NOW.lock().unwrap() = Some(updated);

    let rig = rig(Plan {
        listing: dynamic_listing,
        ..Plan::default()
    });
    assert_eq!(rig.slice("voice.config")["enabled"], false);
    let reply = rig
        .call("voice.devices_refresh", json!(null))
        .await
        .unwrap();
    assert_eq!(reply["inputs"].as_array().unwrap().len(), 2);
    assert_eq!(rig.slice("voice.devices")["inputs"][1]["id"], "usb-mic");
    assert_eq!(rig.slice("voice.devices")["inputs"][1]["name"], "Blue Yeti");
    *DEVICES_NOW.lock().unwrap() = None;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn cancelled_download_exposes_partial_state_with_done_bytes_and_resumes() {
    let whole = body();
    let copy = whole.clone();
    let files = serve(move |request| {
        let start = range_from(request);
        let reply = Response::new(if start > 0 { 206 } else { 200 }, &copy[start..]);
        if start == 0 {
            return reply.cut_after(100_000);
        }
        reply.header(
            "content-range",
            &format!("bytes {start}-{}/{}", copy.len() - 1, copy.len()),
        )
    })
    .await;
    let rig = rig(Plan {
        manifest: Some(manifest(&files.base, &whole)),
        ..Plan::default()
    });
    rig.call(
        "voice.patch",
        json!({"enabled": true, "activation": {"hotkey": HOTKEY}}),
    )
    .await
    .unwrap();
    eventually("listed missing", || {
        rig.slice("voice.models")["models"][0]["state"] == "missing"
    })
    .await;

    rig.call("voice.model_download", json!({"id": "silero-vad"}))
        .await
        .unwrap();
    eventually("partial bytes downloaded", || {
        let shot = rig
            .started
            .app
            .snapshot(&["voice_model:silero-vad".to_owned()]);
        shot.slices
            .first()
            .is_some_and(|s| s.value["done"].as_u64().unwrap_or(0) > 0)
    })
    .await;

    rig.call("voice.model_cancel", json!({"id": "silero-vad"}))
        .await
        .unwrap();
    eventually("partial state published", || {
        rig.slice("voice.models")["models"][0]["state"] == "partial"
    })
    .await;
    let done = rig.slice("voice.models")["models"][0]["done"]
        .as_u64()
        .unwrap_or(0);
    assert!(done > 0 && done < whole.len() as u64);

    rig.call("voice.model_download", json!({"id": "silero-vad"}))
        .await
        .unwrap();
    eventually("resumed to ready", || {
        rig.slice("voice.models")["models"][0]["state"] == "ready"
    })
    .await;
    assert_eq!(rig.slice("voice.models")["models"][0]["done"], whole.len());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn notes_add_and_profile_normalization_work() {
    let rig = rig(Plan::default());
    rig.call("voice.notes_add", json!({"text": "  loves synthwave \n"}))
        .await
        .unwrap();
    assert_eq!(rig.slice("voice.notes"), json!(["loves synthwave"]));
    rig.call("voice.notes_forget", json!({"index": 0}))
        .await
        .unwrap();
    assert_eq!(rig.slice("voice.notes"), json!([]));

    let long_name = format!("  {}  ", "a".repeat(NAME_MAX + 15));
    let long_own = format!("line1\nline2  {}", "b".repeat(OWN_MAX + 20));
    rig.call(
        "voice.patch",
        json!({
            "listener": { "name": long_name },
            "relation": { "role": "own", "own": long_own }
        }),
    )
    .await
    .unwrap();
    let cfg = rig.slice("voice.config");
    assert_eq!(
        cfg["listener"]["name"].as_str().unwrap().chars().count(),
        NAME_MAX
    );
    let own = cfg["relation"]["own"].as_str().unwrap();
    assert!(!own.contains('\n'));
    assert_eq!(own.chars().count(), OWN_MAX);
}
