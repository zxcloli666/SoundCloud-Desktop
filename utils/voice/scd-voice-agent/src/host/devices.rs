use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use voice_audio::{Device, DeviceList, devices};
use voice_engine::Command;

use super::link::Link;
use crate::live::{VoiceDevice, VoiceDevices};

const POLL: Duration = Duration::from_secs(2);
const CHECK_STOP: Duration = Duration::from_millis(50);

fn poll_interval() -> Duration {
    std::env::var("SCD_VOICE_DEVICE_POLL_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&ms| ms > 0)
        .map(Duration::from_millis)
        .unwrap_or(POLL)
}

#[derive(Default)]
pub struct WatchState {
    closed: bool,
    running: Option<Watching>,
}

struct Watching {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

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

fn stop_watching(watching: Option<Watching>) {
    if let Some(watching) = watching {
        watching.stop.store(true, Ordering::Relaxed);
        let _ = watching.thread.join();
    }
}

pub fn shutdown(link: &Link) {
    let running = {
        let mut state = link.watching.lock().unwrap_or_else(PoisonError::into_inner);
        state.closed = true;
        state.running.take()
    };
    stop_watching(running);
}

pub fn watch(link: &Arc<Link>, on: bool) {
    let stopped = {
        let mut state = link.watching.lock().unwrap_or_else(PoisonError::into_inner);
        if state.closed || on == state.running.is_some() {
            return;
        }
        if !on {
            state.running.take()
        } else {
            let stop = Arc::new(AtomicBool::new(false));
            let flag = stop.clone();
            let listing = link.listing;
            let weak = Arc::downgrade(link);
            if let Ok(thread) = std::thread::Builder::new()
                .name("voice-hotplug".into())
                .spawn(move || {
                    let Some(link) = weak.upgrade() else {
                        return;
                    };
                    refresh(&link);
                    drop(link);
                    if flag.load(Ordering::Relaxed) {
                        return;
                    }
                    let watcher = devices::Watcher::start(poll_interval(), listing);
                    while !flag.load(Ordering::Relaxed) {
                        match watcher.changes.recv_timeout(CHECK_STOP) {
                            Ok(list) => {
                                let Some(link) = weak.upgrade() else {
                                    return;
                                };
                                known(&link, list);
                            }
                            Err(RecvTimeoutError::Timeout) => {
                                if weak.strong_count() == 0 {
                                    return;
                                }
                            }
                            Err(RecvTimeoutError::Disconnected) => return,
                        }
                    }
                })
            {
                state.running = Some(Watching { stop, thread });
            }
            None
        }
    };
    stop_watching(stopped);
}
