use std::sync::Weak;
use std::sync::atomic::Ordering;
use std::sync::mpsc::channel;
use std::time::Duration;

use tokio::task;

use super::Engine;
use super::core::{Core, Simulated};
use crate::error::Error;
use crate::event::Event;
use crate::output::{self, Command, OutputDevice};

const POLL_INTERVAL: Duration = Duration::from_secs(2);

impl Engine {
    pub async fn output_devices(&self) -> Result<Vec<OutputDevice>, Error> {
        let engine = self.clone();
        task::spawn_blocking(move || engine.list_outputs())
            .await
            .map_err(|error| Error::Task(error.to_string()))
    }

    pub async fn set_output_device(&self, name: Option<String>) -> Result<(), Error> {
        let engine = self.clone();
        task::spawn_blocking(move || engine.switch_output(name))
            .await
            .map_err(|error| Error::Task(error.to_string()))?
    }

    pub fn follow_default_output(&self, follow: bool) {
        let core = &self.core;
        core.follow_default_output.store(follow, Ordering::Relaxed);
        if follow {
            *core.last_known_default_output.lock().unwrap() = self.default_output();
        }
    }

    pub fn simulate_outputs(&self, names: &[&str]) {
        let simulated = names.first().map(|first| Simulated {
            names: names.iter().map(|name| (*name).to_owned()).collect(),
            default: (*first).to_owned(),
        });
        *self.core.simulated.lock().unwrap() = simulated;
        *self.core.last_known_default_output.lock().unwrap() = self.default_output();
    }

    pub async fn simulate_default_output(&self, name: &str) {
        if let Some(simulated) = self.core.simulated.lock().unwrap().as_mut() {
            name.clone_into(&mut simulated.default);
        }
        let engine = self.clone();
        task::spawn_blocking(move || engine.follow_default_change())
            .await
            .ok();
    }

    fn list_outputs(&self) -> Vec<OutputDevice> {
        let core = &self.core;
        let active = core.active_output.lock().unwrap().clone();
        if let Some(simulated) = core.simulated.lock().unwrap().as_ref() {
            return simulated
                .names
                .iter()
                .map(|name| OutputDevice {
                    name: name.clone(),
                    description: name.clone(),
                    is_default: *name == simulated.default,
                    is_active: active.as_ref() == Some(name),
                })
                .collect();
        }
        if core.silent {
            return Vec::new();
        }
        let follows = core.follow_default_output.load(Ordering::Relaxed);
        output::list_devices(active.as_deref(), follows)
    }

    fn default_output(&self) -> Option<String> {
        let core = &self.core;
        match core.simulated.lock().unwrap().as_ref() {
            Some(simulated) => Some(simulated.default.clone()),
            None if core.silent => None,
            None => output::current_default_output(),
        }
    }

    fn route(&self, name: Option<String>) -> Result<Option<String>, Error> {
        let core = &self.core;
        if !core.silent {
            return output::route(name).map_err(Error::Device);
        }
        let simulated = core.simulated.lock().unwrap();
        match (&name, simulated.as_ref()) {
            (Some(name), Some(simulated)) if !simulated.names.contains(name) => {
                Err(Error::Device(format!("Device '{name}' not found")))
            }
            (_, None) => Err(Error::Device(
                "the engine plays silently and opens no device".into(),
            )),
            _ => Ok(name),
        }
    }

    fn switch_output(&self, name: Option<String>) -> Result<(), Error> {
        let known_default = match name {
            Some(_) => None,
            None => self.default_output(),
        };
        let target = self.route(name)?;
        self.swap_output(target)?;
        if known_default.is_some() {
            *self.core.last_known_default_output.lock().unwrap() = known_default;
        }
        Ok(())
    }

    fn swap_output(&self, name: Option<String>) -> Result<(), Error> {
        self.suppress_stall();
        let (reply, answer) = channel();
        self.core
            .commands
            .send(Command::SwitchDevice { name, reply })
            .map_err(|error| Error::Device(error.to_string()))?;
        let opened = answer
            .recv()
            .map_err(|error| Error::Device(format!("device switch failed: {error}")))?;
        self.reload_current_track()?;
        opened.map_err(Error::Device)
    }

    fn follow_default_change(&self) {
        let core = &self.core;
        if !core.follow_default_output.load(Ordering::Relaxed) {
            return;
        }
        let Some(current) = self.default_output() else {
            return;
        };
        {
            let mut known = core.last_known_default_output.lock().unwrap();
            if known.as_deref() == Some(current.as_str()) {
                return;
            }
            *known = Some(current.clone());
        }
        tracing::info!("default audio output changed to '{current}'");
        match self.swap_output(None) {
            Ok(()) => core.emit(Event::DefaultOutputChanged { name: current }),
            Err(error) => {
                tracing::warn!("failed to follow the default output: {error}");
                core.emit(error.into());
            }
        }
    }
}

pub fn watch_default_output(core: Weak<Core>) {
    std::thread::Builder::new()
        .name("audio-default-output".into())
        .spawn(move || {
            if let Some(core) = core.upgrade() {
                let engine = Engine { core };
                *engine.core.last_known_default_output.lock().unwrap() = engine.default_output();
            }
            #[cfg(target_os = "linux")]
            if !core.upgrade().is_some_and(|core| core.silent) {
                loop {
                    let alive = || follow_once(&core);
                    match output::watch(alive) {
                        Ok(true) => std::thread::sleep(POLL_INTERVAL),
                        Ok(false) => return,
                        Err(()) => {
                            tracing::warn!(
                                "pactl subscribe is not available, polling the default output"
                            );
                            break;
                        }
                    }
                }
            }
            while follow_once(&core) {
                std::thread::sleep(POLL_INTERVAL);
            }
        })
        .ok();
}

fn follow_once(core: &Weak<Core>) -> bool {
    let Some(core) = core.upgrade() else {
        return false;
    };
    Engine { core }.follow_default_change();
    true
}
