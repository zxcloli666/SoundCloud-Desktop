use crate::common;

use std::sync::Mutex;
use std::time::Duration;

use common::fakes::one_device;
use common::rig::{HOTKEY, Plan, eventually, rig};
use serde_json::json;
use voice_audio::{Device, DeviceList, Transport};

static NOW: Mutex<Option<DeviceList>> = Mutex::new(None);

fn listing() -> DeviceList {
    NOW.lock().unwrap().clone().unwrap_or_else(one_device)
}

fn headphones() -> DeviceList {
    let mut list = one_device();
    list.outputs.push(Device {
        id: "pods".into(),
        name: "Pods".into(),
        transport: Transport::Bluetooth,
        default: false,
        group: Some("pods-mic".into()),
    });
    list
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_changed_device_list_is_published_once_and_a_steady_one_never() {
    let poll_ms = std::env::var("SCD_VOICE_DEVICE_POLL_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&ms| ms > 0)
        .unwrap_or(2000);
    let settle = Duration::from_millis(poll_ms * 2 + 500);
    let rig = rig(Plan {
        listing,
        ..Plan::default()
    });
    let patch = json!({"enabled": true, "activation": {"hotkey": HOTKEY}});
    rig.call("voice.patch", patch).await.unwrap();
    eventually("devices shown", || {
        !rig.slice("voice.devices")["inputs"]
            .as_array()
            .unwrap()
            .is_empty()
    })
    .await;
    tokio::time::sleep(settle).await;
    let steady = rig.version("voice.devices");
    tokio::time::sleep(settle).await;
    assert_eq!(rig.version("voice.devices"), steady);

    *NOW.lock().unwrap() = Some(headphones());
    eventually("the new output", || {
        rig.slice("voice.devices")["outputs"][0]["name"] == "Pods"
    })
    .await;
    assert_eq!(
        rig.slice("voice.devices")["outputs"][0]["paired"],
        "pods-mic"
    );
    assert_eq!(
        rig.slice("voice.devices")["outputs"][0]["transport"],
        "bluetooth"
    );
    let changed = rig.version("voice.devices");
    tokio::time::sleep(settle).await;
    assert_eq!(rig.version("voice.devices"), changed);
}
