use std::time::Duration;

use tokio::sync::watch;
use tokio::time::{Instant, sleep_until};

use crate::activity::Activity;
use crate::driver::{DriverError, PresenceDriver};
use crate::input::Input;
use crate::pacing::{Backoff, Limiter};
use crate::show;
use crate::status::DiscordStatus;

const DEBOUNCE: Duration = Duration::from_millis(300);
const HEARTBEAT: Duration = Duration::from_secs(15);

pub(crate) struct Worker {
    driver: Box<dyn PresenceDriver>,
    input: watch::Receiver<Input>,
    stop: watch::Receiver<bool>,
    status: watch::Sender<DiscordStatus>,
    connected: bool,
    sent: Option<Activity>,
    quiet_until: Instant,
    retry_at: Instant,
    refresh_at: Instant,
    limiter: Limiter,
    backoff: Backoff,
}

impl Worker {
    pub(crate) fn new(
        driver: Box<dyn PresenceDriver>,
        input: watch::Receiver<Input>,
        stop: watch::Receiver<bool>,
        status: watch::Sender<DiscordStatus>,
    ) -> Self {
        let now = Instant::now();
        Self {
            driver,
            input,
            stop,
            status,
            connected: false,
            sent: None,
            quiet_until: now,
            retry_at: now,
            refresh_at: now,
            limiter: Limiter::default(),
            backoff: Backoff::default(),
        }
    }

    pub(crate) async fn run(mut self) {
        loop {
            let wake = self.step();
            tokio::select! {
                _ = self.stop.changed() => break,
                changed = self.input.changed() => {
                    if changed.is_err() {
                        break;
                    }
                    self.quiet_until = Instant::now() + DEBOUNCE;
                }
                _ = sleep_until(wake.unwrap_or_else(Instant::now)), if wake.is_some() => {}
            }
        }
        self.release();
    }

    fn step(&mut self) -> Option<Instant> {
        let input = self.input.borrow_and_update().clone();
        let now = Instant::now();
        if !input.prefs.enabled {
            self.release();
            return None;
        }
        match show::build(&input) {
            Some(want) => self.show(want, now),
            None => self.hide(now),
        }
    }

    fn show(&mut self, want: Activity, now: Instant) -> Option<Instant> {
        let stale = self.sent.as_ref().is_none_or(|sent| !want.near(sent));
        let beat = self.connected && self.sent.is_some() && now >= self.refresh_at;
        if !stale && !beat {
            return Some(self.refresh_at);
        }
        let mut at = self.limiter.ready(now);
        if stale {
            at = at.max(self.quiet_until);
        }
        if !self.connected {
            at = at.max(self.retry_at);
        }
        if now < at {
            return Some(at);
        }
        if !self.connected && !self.connect(now) {
            return Some(self.retry_at);
        }
        match self.driver.set(&want) {
            Ok(()) => {
                self.limiter.record(now);
                self.refresh_at = now + HEARTBEAT;
                self.backoff.reset();
                self.sent = Some(want);
                Some(self.refresh_at)
            }
            Err(error) => {
                self.lose(now, &error);
                Some(self.retry_at)
            }
        }
    }

    fn hide(&mut self, now: Instant) -> Option<Instant> {
        self.sent.as_ref()?;
        if !self.connected {
            self.sent = None;
            return None;
        }
        let at = self.limiter.ready(now).max(self.quiet_until);
        if now < at {
            return Some(at);
        }
        match self.driver.clear() {
            Ok(()) => {
                self.limiter.record(now);
                self.sent = None;
                None
            }
            Err(error) => {
                self.lose(now, &error);
                None
            }
        }
    }

    fn connect(&mut self, now: Instant) -> bool {
        match self.driver.connect() {
            Ok(()) => {
                self.connected = true;
                self.status.send_replace(DiscordStatus::Connected);
                tracing::info!("discord connected");
                true
            }
            Err(error) => {
                match error {
                    DriverError::NotRunning => tracing::debug!("discord is not running"),
                    DriverError::Failed(_) => tracing::warn!(%error, "discord connect failed"),
                }
                self.retry_at = now + self.backoff.next();
                self.status.send_replace(DiscordStatus::Unavailable);
                false
            }
        }
    }

    fn lose(&mut self, now: Instant, error: &DriverError) {
        tracing::warn!(%error, "discord connection lost");
        self.driver.close();
        self.connected = false;
        self.sent = None;
        self.retry_at = now + self.backoff.next();
        self.status.send_replace(DiscordStatus::Unavailable);
    }

    fn release(&mut self) {
        if self.connected {
            let _ = self.driver.clear();
            self.driver.close();
        }
        self.connected = false;
        self.sent = None;
        self.backoff.reset();
        self.retry_at = Instant::now();
        self.status.send_replace(DiscordStatus::Idle);
    }
}
