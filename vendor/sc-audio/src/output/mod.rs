mod backoff;
mod cpal_host;
mod devices;
mod open;
#[cfg(target_os = "linux")]
mod pactl;
mod silent;
mod sink;
mod thread;

use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use tokio::sync::broadcast;

use crate::clock::AudioClock;
use crate::event::Event;
use crate::master::Master;

pub use devices::{OutputDevice, current_default_output, list_devices, route};
#[cfg(target_os = "linux")]
pub use pactl::watch;
pub use silent::StepConfig;
pub use sink::{ClockHooks, OutputProbe, OutputTick};
pub use thread::spawn;

pub enum Command {
    SwitchDevice {
        name: Option<String>,
        reply: Sender<Result<(), String>>,
    },
    Reconnect,
    Shutdown,
}

pub struct Handles {
    pub commands: Sender<Command>,
    pub events: broadcast::Sender<Event>,
    pub error_flag: Arc<AtomicBool>,
    pub reconnected: Arc<AtomicBool>,
    pub follow_default_output: Arc<AtomicBool>,
    pub active_output: Arc<Mutex<Option<String>>>,
    pub master: Arc<Master>,
    pub silent: bool,
    pub step: Option<StepConfig>,
    pub clock: Arc<AudioClock>,
    pub speed_bits: Arc<AtomicU64>,
    pub output_format: Arc<AtomicU64>,
    pub probe: Option<OutputProbe>,
}

impl Handles {
    pub fn hooks(&self) -> ClockHooks {
        ClockHooks {
            clock: self.clock.clone(),
            speed_bits: self.speed_bits.clone(),
            probe: self.probe.clone(),
        }
    }
}
