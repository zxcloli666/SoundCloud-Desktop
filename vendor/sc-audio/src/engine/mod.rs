mod clock;
mod core;
mod deferred;
#[cfg(test)]
mod device_tests;
mod devices;
mod load;
#[cfg(test)]
mod reconnect_tests;
#[cfg(test)]
mod seek_tests;
mod settings;
mod supervisor;
#[cfg(test)]
mod switch_seek_tests;
#[cfg(test)]
mod tests;
mod transport;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Condvar, Mutex};

use sc_audio_diag::{AudioSnapshot, AudioStats, AudioTraceRing, TraceEntry, WavTap};
use tokio::sync::broadcast;

use crate::analyser::Frame;
use crate::clock::{AudioClock, OutputFormat};
use crate::event::Event;
use crate::master::Master;
use crate::output::{self, Handles, OutputProbe, PowerMode, StepConfig};
use crate::preview::Preview;
use core::{EVENT_BACKLOG, Parts};

pub(crate) use core::Core;
pub use load::{LoadOptions, Loaded};
pub(crate) use supervisor::TICK;

#[derive(Clone, Debug, Default)]
pub struct EngineConfig {
    pub cache_dir: Option<PathBuf>,
    pub silent: bool,
}

#[derive(Clone)]
pub struct Engine {
    core: Arc<Core>,
}

impl Engine {
    pub fn start(config: EngineConfig) -> Self {
        Self::start_inner(config, PowerMode::Interactive, None, None)
    }

    pub fn start_with_power(config: EngineConfig, power_mode: PowerMode) -> Self {
        Self::start_inner(config, power_mode, None, None)
    }

    pub fn start_stepping(
        config: EngineConfig,
        step: StepConfig,
        probe: Option<OutputProbe>,
    ) -> Self {
        Self::start_inner(config, PowerMode::Interactive, Some(step), probe)
    }

    fn start_inner(
        config: EngineConfig,
        power_mode: PowerMode,
        step: Option<StepConfig>,
        probe: Option<OutputProbe>,
    ) -> Self {
        let (commands, command_rx) = std::sync::mpsc::channel();
        let (events, _) = broadcast::channel(EVENT_BACKLOG);
        let device_error = Arc::new(AtomicBool::new(false));
        let device_reconnected = Arc::new(AtomicBool::new(false));
        let follow_default_output = Arc::new(AtomicBool::new(true));
        let active_output = Arc::new(Mutex::new(None));
        let master = Master::new();
        let audio_clock = Arc::new(AudioClock::new());
        let speed_bits = Arc::new(AtomicU64::new(1.0f64.to_bits()));
        let output_format = Arc::new(AtomicU64::new(OutputFormat::SILENT.pack()));
        let silent = config.silent || step.is_some();
        let stats = Arc::new(AudioStats::new());
        let trace = Arc::new(AudioTraceRing::default());
        let wav_tap = Arc::new(WavTap::new());
        let wake = Arc::new((Mutex::new(false), Condvar::new()));

        let mixer = output::spawn(
            Handles {
                commands: commands.clone(),
                events: events.clone(),
                error_flag: device_error.clone(),
                reconnected: device_reconnected.clone(),
                follow_default_output: follow_default_output.clone(),
                active_output: active_output.clone(),
                master: master.clone(),
                silent,
                power_mode,
                step,
                clock: audio_clock.clone(),
                speed_bits: speed_bits.clone(),
                output_format: output_format.clone(),
                probe,
                stats: stats.clone(),
                trace: trace.clone(),
                wav_tap: wav_tap.clone(),
                wake: wake.clone(),
            },
            command_rx,
        );

        let core = Arc::new(Core::new(Parts {
            mixer,
            commands,
            events,
            device_error,
            device_reconnected,
            follow_default_output,
            active_output,
            master,
            audio_clock,
            speed_bits,
            output_format,
            cache_dir: config.cache_dir,
            silent,
            stats,
            trace,
            wav_tap,
            wake,
        }));
        supervisor::spawn(Arc::downgrade(&core));
        if !silent {
            devices::watch_default_output(Arc::downgrade(&core));
        }
        Self { core }
    }

    pub fn debug_snapshot(&self) -> AudioSnapshot {
        self.core.stats.snapshot()
    }

    pub fn dump_trace(&self) -> Vec<TraceEntry> {
        self.core.trace.dump()
    }

    pub fn stats(&self) -> Arc<AudioStats> {
        self.core.stats.clone()
    }

    pub fn trace(&self) -> Arc<AudioTraceRing> {
        self.core.trace.clone()
    }

    pub fn wav_tap(&self) -> Arc<WavTap> {
        self.core.wav_tap.clone()
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.core.events.subscribe()
    }

    pub fn subscribe_spectrum(&self) -> broadcast::Receiver<Frame> {
        self.core.spectrum.subscribe()
    }

    pub fn spectrum_running(&self) -> bool {
        self.core
            .analyser
            .enabled
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn preview(&self) -> Preview {
        Preview::new(self.core.clone())
    }

    pub fn master(&self) -> Arc<Master> {
        self.core.master.clone()
    }
}
