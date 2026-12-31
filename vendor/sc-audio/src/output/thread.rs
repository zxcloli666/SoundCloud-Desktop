use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rodio::mixer::Mixer;

use super::backoff::{MAX_RECONNECT_DELAY, RECONNECT_DELAY, next_delay};
use super::open::open_device_sink;
use super::silent::Output;
use super::sink::DeviceSink;
use super::{Command, Handles};

pub fn spawn(handles: Handles, commands: Receiver<Command>) -> Arc<Mutex<Mixer>> {
    let (mixer_tx, mixer_rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("audio-output".into())
        .spawn(move || {
            let mut thread = OutputThread::start(handles);
            mixer_tx.send(thread.shared_mixer.clone()).ok();
            thread.run(commands);
        })
        .expect("failed to spawn audio thread");
    mixer_rx.recv().expect("audio thread failed to init")
}

struct OutputThread {
    handles: Handles,
    output: Output,
    shared_mixer: Arc<Mutex<Mixer>>,
    reconnect_at: Option<Instant>,
    reconnect_delay: Duration,
    last_reconnect: Option<Instant>,
}

impl OutputThread {
    fn start(handles: Handles) -> Self {
        let output = match (handles.step, handles.silent) {
            (Some(step), _) => Output::stepping(step, handles.master.clone(), handles.hooks()),
            (None, true) => Output::silent(),
            (None, false) => open_default(&handles),
        };
        handles
            .output_format
            .store(output.format().pack(), Ordering::Release);
        let (buf_dur, est_latency) = output.timing();
        handles
            .clock
            .set_buffered(output.is_buffered(), buf_dur, est_latency);
        let shared_mixer = Arc::new(Mutex::new(output.mixer().clone()));
        handles.master.set_voice(output.voice().clone());
        let reconnect_at = (output.is_silent() && !handles.silent && handles.step.is_none())
            .then(|| Instant::now() + RECONNECT_DELAY);
        Self {
            handles,
            output,
            shared_mixer,
            reconnect_at,
            reconnect_delay: RECONNECT_DELAY,
            last_reconnect: None,
        }
    }

    fn run(&mut self, commands: Receiver<Command>) {
        loop {
            let command = match self.reconnect_at {
                Some(at) => commands.recv_timeout(at.saturating_duration_since(Instant::now())),
                None => commands.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };

            match command {
                Ok(Command::SwitchDevice { name, reply }) => {
                    reply.send(self.switch_device(name)).ok();
                }
                Ok(Command::Reconnect) => self.schedule_reconnect(),
                Ok(Command::Shutdown) => return,
                Err(RecvTimeoutError::Timeout) => self.reconnect(),
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn switch_device(&mut self, name: Option<String>) -> Result<(), String> {
        if self.handles.silent || self.handles.step.is_some() {
            *self.handles.active_output.lock().unwrap() = name;
            return Ok(());
        }
        self.output = Output::silent();
        let opened = match open_device_sink(name.as_deref(), &self.handles) {
            Ok(sink) => {
                self.output = device_output(name.as_deref(), sink);
                *self.handles.active_output.lock().unwrap() = name;
                Ok(())
            }
            Err(error) => {
                self.forget_selected_output();
                self.output = open_default(&self.handles);
                Err(error)
            }
        };
        self.handles
            .output_format
            .store(self.output.format().pack(), Ordering::Release);
        let (buf_dur, est_latency) = self.output.timing();
        self.handles
            .clock
            .set_buffered(self.output.is_buffered(), buf_dur, est_latency);
        *self.shared_mixer.lock().unwrap() = self.output.mixer().clone();
        self.handles.master.set_voice(self.output.voice().clone());
        self.reconnect_at = self
            .output
            .is_silent()
            .then(|| Instant::now() + self.reconnect_delay);
        opened
    }

    fn schedule_reconnect(&mut self) {
        if self.reconnect_at.is_some() || self.handles.silent || self.handles.step.is_some() {
            return;
        }
        self.reconnect_delay = next_delay(
            self.reconnect_delay,
            self.last_reconnect.map(|at| at.elapsed()),
        );
        if self.reconnect_delay > RECONNECT_DELAY {
            tracing::warn!(
                "audio output keeps failing, reconnecting in {} ms",
                self.reconnect_delay.as_millis()
            );
        }
        self.reconnect_at = Some(Instant::now() + self.reconnect_delay);
    }

    fn reconnect(&mut self) {
        self.last_reconnect = Some(Instant::now());
        let was_silent = self.output.is_silent();
        if !was_silent {
            self.output = Output::silent();
        }

        match self.reopen() {
            Ok((name, sink)) => {
                self.output = device_output(name.as_deref(), sink);
                self.reconnect_at = None;
            }
            Err(error) => {
                if !was_silent {
                    log_no_output(&error);
                }
                self.reconnect_delay = (self.reconnect_delay * 2).min(MAX_RECONNECT_DELAY);
                self.reconnect_at = Some(Instant::now() + self.reconnect_delay);
            }
        }

        if !(was_silent && self.output.is_silent()) {
            self.handles
                .output_format
                .store(self.output.format().pack(), Ordering::Release);
            let (buf_dur, est_latency) = self.output.timing();
            self.handles
                .clock
                .set_buffered(self.output.is_buffered(), buf_dur, est_latency);
            *self.shared_mixer.lock().unwrap() = self.output.mixer().clone();
            self.handles.master.set_voice(self.output.voice().clone());
            self.handles.reconnected.store(true, Ordering::Release);
            self.handles.wake_supervisor();
        }
    }

    fn reopen(&self) -> Result<(Option<String>, DeviceSink), String> {
        let selected = self.handles.active_output.lock().unwrap().clone();
        if let Some(id) = selected {
            match open_device_sink(Some(&id), &self.handles) {
                Ok(sink) => return Ok((Some(id), sink)),
                Err(error) => {
                    tracing::warn!("{error}, falling back to the default output");
                    self.forget_selected_output();
                }
            }
        }
        open_device_sink(None, &self.handles).map(|sink| (None, sink))
    }

    fn forget_selected_output(&self) {
        *self.handles.active_output.lock().unwrap() = None;
        self.handles
            .follow_default_output
            .store(true, Ordering::Relaxed);
    }
}

fn open_default(handles: &Handles) -> Output {
    match open_device_sink(None, handles) {
        Ok(sink) => device_output(None, sink),
        Err(error) => {
            log_no_output(&error);
            Output::silent()
        }
    }
}

fn device_output(name: Option<&str>, sink: DeviceSink) -> Output {
    let config = sink.config();
    tracing::info!(
        "audio output opened on {}: {} ch, {} Hz, {:?}, buffer {:?}",
        name.unwrap_or("default"),
        config.channels,
        config.sample_rate,
        config.sample_format,
        config.buffer_size,
    );
    Output::Device(sink)
}

fn log_no_output(error: &str) {
    tracing::warn!("{error}, playing silently until an output device appears");
}
