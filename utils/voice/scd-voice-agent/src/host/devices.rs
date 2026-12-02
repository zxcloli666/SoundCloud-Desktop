use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, PoisonError};
use std::time::Duration;

use voice_audio::{Device, DeviceList, devices};
use voice_engine::Command;

use super::link::Link;
use crate::live::{VoiceDevice, VoiceDevices};

const POLL: Duration = Duration::from_secs(2);
const CHECK_STOP: Duration = Duration::from_millis(500);

fn info(device: &Device) -> VoiceDevice {
    VoiceDevice {
        id: device.id.clone(),
        name: device.name.clone(),
        transport: device.transport.as_str().to_owned(),
        default: device.default,
        paired: device.group.clone(),
    }
}

pub fn shape(list: &DeviceList) -> VoiceDevices {
    VoiceDevices {
        inputs: list.inputs.iter().map(info).collect(),
        outputs: list.outputs.iter().map(info).collect(),
    }
}

fn known(link: &Link, list: DeviceList) {
    *link.devices.lock().unwrap_or_else(PoisonError::into_inner) = Some(list.clone());
    link.slices.devices.put(shape(&list));
    link.send(Command::Devices(list));
}

pub fn refresh(link: &Link) -> DeviceList {
    let list = (link.listing)();
    known(link, list.clone());
    list
}

pub fn current(link: &Link) -> DeviceList {
    let list = link
        .devices
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    list.unwrap_or_else(|| refresh(link))
}

pub fn watch(link: &Arc<Link>, on: bool) {
    let mut running = link.watching.lock().unwrap_or_else(PoisonError::into_inner);
    if on == running.is_some() {
        return;
    }
    if let Some(stop) = running.take() {
        stop.store(true, Ordering::Relaxed);
        return;
    }
    let stop = Arc::new(AtomicBool::new(false));
    *running = Some(stop.clone());
    let listing = link.listing;
    let weak = Arc::downgrade(link);
    let _ = std::thread::Builder::new()
        .name("voice-hotplug".into())
        .spawn(move || {
            let Some(link) = weak.upgrade() else {
                return;
            };
            refresh(&link);
            drop(link);
            let watcher = devices::Watcher::start(POLL, listing);
            while !stop.load(Ordering::Relaxed) {
                match watcher.changes.recv_timeout(CHECK_STOP) {
                    Ok(list) => {
                        let Some(link) = weak.upgrade() else {
                            return;
                        };
                        known(&link, list);
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        });
}
