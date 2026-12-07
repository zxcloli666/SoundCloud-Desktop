use std::sync::Arc;
use std::time::{Duration, Instant};

use scd_host::Host;
use tao::event_loop::EventLoopProxy;
use tokio::runtime::Handle;
use tokio::task::AbortHandle;
use wry::WebContext;

use crate::UserEvent;
use crate::config::parse_rgba;
use crate::main_window::MainWindowHost;
use crate::minimize::{
    CaptureOutcome, MINIMIZE_UNLOAD_DELAY, MinimizeDecision, MinimizeEvent, RESTORE_SWAP_FALLBACK,
    SNAPSHOT_CAPTURE_TIMEOUT,
};
use crate::snapshot::{self, PlatformSnapshotLayer};

impl MainWindowHost {
    pub fn request_minimize(
        &mut self,
        host: &Host,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        match self.minimize.on_minimize_cmd(self.webview.is_some()) {
            MinimizeDecision::CaptureThenMinimize(seq) => {
                self.sync_intercept_flag();
                self.start_capture(seq, proxy, runtime);
            }
            MinimizeDecision::MinimizeAndArmUnload(seq) => {
                self.sync_intercept_flag();
                self.visibility.mark_main_minimized_keep_view(host);
                self.report(host);
                self.snapshot.finish_minimize(&self.window);
                self.arm_unload_timer(seq, proxy, runtime);
            }
            MinimizeDecision::MinimizeOnly => {
                self.visibility
                    .mark_main_minimized(self.webview.as_ref(), host);
                self.report(host);
                self.snapshot.finish_minimize(&self.window);
            }
            MinimizeDecision::CaptureAndArmUnload(_)
            | MinimizeDecision::ArmUnloadOnly(_)
            | MinimizeDecision::Ignore => {}
        }
    }

    pub fn handle_minimize_event(
        &mut self,
        event: MinimizeEvent,
        web_context: &mut WebContext,
        host: &Arc<Host>,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        match event {
            MinimizeEvent::OsWillMinimize => {
                let defer = cfg!(windows);
                match self
                    .minimize
                    .on_os_will_minimize(self.webview.is_some(), defer)
                {
                    MinimizeDecision::CaptureThenMinimize(seq) => {
                        self.sync_intercept_flag();
                        self.start_capture(seq, proxy, runtime);
                    }
                    MinimizeDecision::CaptureAndArmUnload(seq) => {
                        self.sync_intercept_flag();
                        self.visibility.mark_main_minimized_keep_view(host);
                        self.report(host);
                        self.arm_unload_timer(seq, proxy, runtime);
                        self.start_capture(seq, proxy, runtime);
                    }
                    MinimizeDecision::ArmUnloadOnly(seq) => {
                        self.sync_intercept_flag();
                        self.visibility.mark_main_minimized_keep_view(host);
                        self.report(host);
                        self.arm_unload_timer(seq, proxy, runtime);
                    }
                    MinimizeDecision::MinimizeAndArmUnload(_)
                    | MinimizeDecision::MinimizeOnly
                    | MinimizeDecision::Ignore => {}
                }
            }
            MinimizeEvent::OsMinimized => {
                if let MinimizeDecision::ArmUnloadOnly(seq) =
                    self.minimize.on_os_minimized(self.webview.is_some())
                {
                    self.sync_intercept_flag();
                    self.visibility.mark_main_minimized_keep_view(host);
                    self.report(host);
                    self.arm_unload_timer(seq, proxy, runtime);
                }
                if !self.minimize.is_capturing()
                    && self.capture_timer.is_none()
                    && self.minimize.is_minimized_phase()
                {
                    self.visibility
                        .hide_webview_if_minimized(self.webview.as_ref());
                }
            }
            MinimizeEvent::SnapshotReady(seq) | MinimizeEvent::CaptureTimeout(seq) => {
                let timed_out = matches!(event, MinimizeEvent::CaptureTimeout(_));
                let pending = snapshot::take_pending_snapshot(seq);
                self.cancel_capture_timer();
                match self.minimize.on_capture_finished(seq) {
                    CaptureOutcome::Accept {
                        seq,
                        minimize_after,
                    } => {
                        if let Some(img) = pending {
                            self.snapshot.set_snapshot(img);
                        } else if timed_out {
                            tracing::warn!(seq, "[MainWindow] minimize snapshot timed out");
                        }
                        self.arm_unload_timer(seq, proxy, runtime);
                        if minimize_after {
                            self.visibility.mark_main_minimized_keep_view(host);
                            self.report(host);
                            self.snapshot.finish_minimize(&self.window);
                        } else if self.window.is_minimized() {
                            self.visibility
                                .hide_webview_if_minimized(self.webview.as_ref());
                        }
                        self.sync_intercept_flag();
                    }
                    CaptureOutcome::StoreLate => {
                        if let Some(img) = pending {
                            self.snapshot.set_snapshot(img);
                        }
                        if self.window.is_minimized() {
                            self.visibility
                                .hide_webview_if_minimized(self.webview.as_ref());
                        }
                    }
                    CaptureOutcome::Discard => drop(pending),
                }
            }
            MinimizeEvent::UnloadTimer(seq) => {
                self.unload_timer = None;
                #[cfg(target_os = "macos")]
                let not_hidden = true;
                #[cfg(not(target_os = "macos"))]
                let not_hidden = self.window.is_visible();
                let minimized = self.window.is_minimized();
                if self.minimize.on_unload_timer(seq, not_hidden, minimized) {
                    let latest_bg = host.themes().look().bg;
                    self.apply_background(&latest_bg);
                    let rgba = parse_rgba(&self.bg_hex);
                    let dims = self.snapshot.snapshot_dimensions();
                    self.snapshot.show_snapshot(&self.window, rgba);
                    self.webview = None;
                    self.paint.clear();
                    host.hotkeys().set_suspended(false);
                    self.visibility.set_main_visible(None, host, false);
                    self.report(host);
                    self.sync_intercept_flag();
                    tracing::info!(?dims, "[MainWindow] unloaded webview after minimize delay");
                }
            }
            MinimizeEvent::OsRestored => {
                if !self.window.is_minimized() {
                    self.restore_if_minimized(web_context, host, proxy, runtime, false);
                }
            }
            MinimizeEvent::SwapFallback(seq) => {
                self.swap_timer = None;
                if self.minimize.on_swap_fallback(seq) {
                    let t0 = Instant::now();
                    if let Some(view) = &self.webview {
                        self.snapshot.swap_to_live(&self.window, view);
                    } else {
                        self.snapshot.clear_and_hide(&self.window);
                    }
                    tracing::warn!(
                        swap_ms = format_args!("{:.2}", t0.elapsed().as_secs_f64() * 1000.0),
                        "[MainWindow] swap fallback triggered before first paint"
                    );
                    self.sync_intercept_flag();
                }
            }
        }
    }

    pub(crate) fn is_snapshot_capture_pending(&self) -> bool {
        self.minimize.is_capturing()
            || self.capture_timer.is_some()
            || (self.window.is_minimized() && self.minimize.can_capture(self.webview.is_some()))
    }

    pub(crate) fn sync_intercept_flag(&self) {
        self.snapshot
            .set_can_intercept_minimize(self.minimize.can_capture(self.webview.is_some()));
    }

    pub(crate) fn cancel_all_minimize_timers(&mut self) {
        abort_timer(&mut self.capture_timer);
        abort_timer(&mut self.unload_timer);
        abort_timer(&mut self.swap_timer);
    }

    pub(crate) fn cancel_capture_timer(&mut self) {
        abort_timer(&mut self.capture_timer);
    }

    pub(crate) fn cancel_unload_timer(&mut self) {
        abort_timer(&mut self.unload_timer);
    }

    pub(crate) fn cancel_swap_timer(&mut self) {
        abort_timer(&mut self.swap_timer);
    }

    fn start_capture(&mut self, seq: u64, proxy: &EventLoopProxy<UserEvent>, runtime: &Handle) {
        abort_timer(&mut self.capture_timer);
        let Some(view) = &self.webview else {
            let _ = proxy.send_event(UserEvent::Minimize(MinimizeEvent::SnapshotReady(seq)));
            return;
        };
        self.capture_timer = Some(spawn_delay(
            runtime,
            proxy,
            SNAPSHOT_CAPTURE_TIMEOUT,
            MinimizeEvent::CaptureTimeout(seq),
        ));
        PlatformSnapshotLayer::capture_webview(view, seq, proxy);
    }

    fn arm_unload_timer(&mut self, seq: u64, proxy: &EventLoopProxy<UserEvent>, runtime: &Handle) {
        abort_timer(&mut self.unload_timer);
        self.unload_timer = Some(spawn_delay(
            runtime,
            proxy,
            MINIMIZE_UNLOAD_DELAY,
            MinimizeEvent::UnloadTimer(seq),
        ));
    }

    pub(crate) fn arm_swap_fallback(
        &mut self,
        seq: u64,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        abort_timer(&mut self.swap_timer);
        self.swap_timer = Some(spawn_delay(
            runtime,
            proxy,
            RESTORE_SWAP_FALLBACK,
            MinimizeEvent::SwapFallback(seq),
        ));
    }
}

fn abort_timer(slot: &mut Option<AbortHandle>) {
    if let Some(handle) = slot.take() {
        handle.abort();
    }
}

fn spawn_delay(
    runtime: &Handle,
    proxy: &EventLoopProxy<UserEvent>,
    delay: Duration,
    event: MinimizeEvent,
) -> AbortHandle {
    let tx = proxy.clone();
    runtime
        .spawn(async move {
            tokio::time::sleep(delay).await;
            let _ = tx.send_event(UserEvent::Minimize(event));
        })
        .abort_handle()
}
