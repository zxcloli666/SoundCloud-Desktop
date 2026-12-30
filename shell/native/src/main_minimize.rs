use std::sync::Arc;
use std::time::Instant;

use scd_host::Host;
use tao::event_loop::EventLoopProxy;
use tokio::runtime::Handle;
use wry::WebContext;

use crate::UserEvent;
use crate::config::parse_rgba;
use crate::main_window::MainWindowHost;
use crate::minimize::{CaptureOutcome, MinimizeDecision, MinimizeEvent, UnloadDecision};
use crate::snapshot;

impl MainWindowHost {
    fn retain_minimized(&mut self, host: &Host) -> bool {
        if self.webview.is_none() || !self.keep_webview() {
            return false;
        }
        self.cancel_all_minimize_timers();
        self.minimize.retain_minimized();
        self.sync_intercept_flag();
        self.visibility
            .mark_main_minimized(self.webview.as_ref(), host);
        self.report(host);
        true
    }

    pub fn request_minimize(
        &mut self,
        host: &Host,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        if self.load_error.is_active() {
            self.snapshot.finish_minimize(&self.window);
            return;
        }
        self.load_error.disarm_watchdog();
        if self.retain_minimized(host) {
            self.snapshot.finish_minimize(&self.window);
            return;
        }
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
        if self.load_error.is_active() {
            return;
        }
        match event {
            MinimizeEvent::OsWillMinimize => self.handle_os_will_minimize(host, proxy, runtime),
            MinimizeEvent::OsMinimized => self.handle_os_minimized(host, proxy, runtime),
            MinimizeEvent::SnapshotReady(seq) => {
                self.handle_capture_done(seq, false, host, proxy, runtime);
            }
            MinimizeEvent::CaptureTimeout(seq) => {
                self.handle_capture_done(seq, true, host, proxy, runtime);
            }
            MinimizeEvent::UnloadTimer(seq) => {
                self.handle_unload_timer(seq, web_context, host, proxy, runtime);
            }
            MinimizeEvent::OsRestored => {
                if !self.window.is_minimized() {
                    self.restore_if_minimized(web_context, host, proxy, runtime, false);
                }
            }
            MinimizeEvent::OsOccluded => self.handle_os_occluded(proxy, runtime),
            MinimizeEvent::OsVisible => {
                self.handle_os_visible(web_context, host, proxy, runtime);
            }
            MinimizeEvent::OcclusionRecheck => {
                self.handle_occlusion_recheck(web_context, host, proxy, runtime);
            }
            MinimizeEvent::SwapFallback(seq) => self.handle_swap_fallback(seq),
        }
    }

    pub(crate) fn is_snapshot_capture_pending(&self) -> bool {
        self.minimize.is_capturing()
            || self.capture_timer.is_some()
            || (self.window.is_minimized()
                && !self.keep_webview()
                && self.minimize.can_capture(self.webview.is_some()))
    }

    pub(crate) fn sync_intercept_flag(&self) {
        self.snapshot.set_can_intercept_minimize(
            !self.keep_webview() && self.minimize.can_capture(self.webview.is_some()),
        );
    }

    pub(crate) fn on_keep_webview_changed(
        &mut self,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        self.sync_intercept_flag();
        if self.keep_webview() {
            self.stop_occlusion_poll();
        } else if !self.window.is_focused() {
            self.on_main_focus_occlusion(false, proxy, runtime);
        }
    }

    fn handle_os_will_minimize(
        &mut self,
        host: &Host,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        let defer = cfg!(windows);
        if self.retain_minimized(host) {
            if defer {
                self.snapshot.finish_minimize(&self.window);
            }
            return;
        }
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

    fn handle_os_minimized(
        &mut self,
        host: &Host,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        if self.retain_minimized(host) {
            return;
        }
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

    fn handle_capture_done(
        &mut self,
        seq: u64,
        timed_out: bool,
        host: &Host,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        let pending = snapshot::take_pending_snapshot(seq);
        self.cancel_capture_timer();
        let still_hidden = self.is_window_not_hidden()
            && !self.window.is_focused()
            && (self.window.is_minimized() || self.snapshot.is_occluded(&self.window));
        match self.minimize.on_capture_finished(seq, still_hidden) {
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
            CaptureOutcome::UnloadNow => {
                if let Some(img) = pending {
                    self.snapshot.set_snapshot(img);
                } else if timed_out {
                    tracing::warn!(seq, "[MainWindow] occlusion snapshot timed out");
                }
                self.unload_webview_with_snapshot(host, "occlusion");
            }
            CaptureOutcome::CancelUnload => {
                drop(pending);
                self.sync_intercept_flag();
                tracing::info!(
                    seq,
                    "[MainWindow] window uncovered during occlusion snapshot, kept live webview"
                );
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

    fn handle_unload_timer(
        &mut self,
        seq: u64,
        web_context: &mut WebContext,
        host: &Arc<Host>,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        self.unload_timer = None;
        if self.keep_webview() {
            if self.minimize.is_minimized_phase() {
                self.retain_minimized(host);
            } else if self.minimize.needs_restore_on_visible() {
                self.restore_if_minimized(web_context, host, proxy, runtime, false);
            }
            return;
        }
        let not_hidden = self.is_window_not_hidden();
        let minimized = effective_minimized(
            self.window.is_minimized(),
            self.snapshot.is_minimize_state_reliable(),
            self.window.is_focused(),
            self.minimize.is_minimized_phase(),
        );
        let occluded = not_hidden
            && !minimized
            && !self.window.is_focused()
            && self.snapshot.is_occluded(&self.window);
        match self
            .minimize
            .on_unload_timer(seq, not_hidden, minimized, occluded)
        {
            UnloadDecision::UnloadNow => {
                let reason = if minimized { "minimize" } else { "occlusion" };
                self.unload_webview_with_snapshot(host, reason);
            }
            UnloadDecision::CaptureThenUnload(cap_seq) => {
                self.sync_intercept_flag();
                self.start_capture(cap_seq, proxy, runtime);
            }
            UnloadDecision::RestoreVisible => {
                self.restore_if_minimized(web_context, host, proxy, runtime, false);
            }
            UnloadDecision::Ignore => {}
        }
    }

    fn handle_swap_fallback(&mut self, seq: u64) {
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

    fn unload_webview_with_snapshot(&mut self, host: &Host, reason: &str) {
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
        tracing::info!(?dims, reason, "[MainWindow] unloaded webview after delay");
    }
}

fn effective_minimized(
    os_minimized: bool,
    minimize_state_reliable: bool,
    focused: bool,
    in_minimized_phase: bool,
) -> bool {
    os_minimized || (!minimize_state_reliable && !focused && in_minimized_phase)
}

#[cfg(test)]
mod tests {
    use super::effective_minimized;

    #[test]
    fn reliable_platform_trusts_os_minimized_state() {
        assert!(effective_minimized(true, true, false, true));
        assert!(!effective_minimized(false, true, false, true));
        assert!(!effective_minimized(false, true, true, true));
    }

    #[test]
    fn wayland_unloads_unfocused_minimized_window_even_when_os_flag_stays_false() {
        assert!(effective_minimized(false, false, false, true));
        assert!(!effective_minimized(false, false, true, true));
        assert!(!effective_minimized(false, false, false, false));
        assert!(effective_minimized(true, false, false, false));
    }
}
