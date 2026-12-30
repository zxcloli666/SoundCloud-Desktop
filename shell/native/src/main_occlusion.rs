use std::sync::Arc;
use std::time::Duration;

use scd_host::Host;
use tao::event_loop::EventLoopProxy;
use tokio::runtime::Handle;
use wry::WebContext;

use crate::UserEvent;
use crate::main_window::MainWindowHost;
use crate::minimize::MinimizeEvent;
use crate::snapshot::PlatformSnapshotLayer;

const X11_OCCLUSION_POLL_INTERVAL: Duration = Duration::from_secs(1);

impl MainWindowHost {
    pub(crate) fn on_main_focus_occlusion(
        &mut self,
        focused: bool,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        if self.load_error.is_active() {
            return;
        }
        if focused || self.keep_webview() {
            self.stop_occlusion_poll();
            return;
        }
        if self.snapshot.needs_unfocused_occlusion_poll() {
            self.start_occlusion_poll(proxy, runtime);
        }
        if self.is_window_not_hidden()
            && !self.window.is_minimized()
            && self.snapshot.is_occluded(&self.window)
        {
            self.begin_occluded_wait(proxy, runtime);
        }
    }

    pub(crate) fn handle_os_occluded(
        &mut self,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        if self.load_error.is_active() {
            return;
        }
        if self.is_window_not_hidden() && !self.window.is_minimized() && !self.window.is_focused() {
            self.begin_occluded_wait(proxy, runtime);
        }
    }

    pub(crate) fn handle_os_visible(
        &mut self,
        web_context: &mut WebContext,
        host: &Arc<Host>,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        if self.load_error.is_active() {
            return;
        }
        if self.is_window_not_hidden()
            && !self.window.is_minimized()
            && self.minimize.needs_restore_on_visible()
        {
            self.restore_if_minimized(web_context, host, proxy, runtime, false);
        }
    }

    pub(crate) fn handle_occlusion_recheck(
        &mut self,
        web_context: &mut WebContext,
        host: &Arc<Host>,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
        self.snapshot.clear_occlusion_recheck();
        if self.load_error.is_active() || !self.is_window_not_hidden() || self.window.is_minimized()
        {
            return;
        }
        let occluded = !self.window.is_focused() && self.snapshot.is_occluded(&self.window);
        if occluded {
            self.begin_occluded_wait(proxy, runtime);
        } else if self.minimize.needs_restore_on_visible() {
            self.restore_if_minimized(web_context, host, proxy, runtime, false);
        }
    }

    pub(crate) fn is_window_not_hidden(&self) -> bool {
        if self.hidden_to_tray {
            return false;
        }
        #[cfg(target_os = "macos")]
        {
            true
        }
        #[cfg(not(target_os = "macos"))]
        {
            self.window.is_visible()
        }
    }

    pub(crate) fn stop_occlusion_poll(&mut self) {
        if let Some(handle) = self.occlusion_poll_timer.take() {
            handle.abort();
        }
    }

    fn begin_occluded_wait(&mut self, proxy: &EventLoopProxy<UserEvent>, runtime: &Handle) {
        if self.keep_webview() {
            return;
        }
        if let Some(seq) = self.minimize.on_occluded(self.webview.is_some()) {
            self.sync_intercept_flag();
            if let Some(view) = &self.webview {
                // Capture while the compositor surface is still live, before OS occlusion
                // suspends/evicts the GPU frame during the unload delay.
                PlatformSnapshotLayer::capture_webview(view, seq, proxy);
            }
            self.arm_unload_timer(seq, proxy, runtime);
            tracing::debug!(seq, "[MainWindow] window occluded, armed unload timer");
        }
    }

    fn start_occlusion_poll(&mut self, proxy: &EventLoopProxy<UserEvent>, runtime: &Handle) {
        if self.occlusion_poll_timer.is_some() {
            return;
        }
        let tx = proxy.clone();
        self.occlusion_poll_timer = Some(
            runtime
                .spawn(async move {
                    let mut interval = tokio::time::interval(X11_OCCLUSION_POLL_INTERVAL);
                    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                    interval.tick().await;
                    loop {
                        interval.tick().await;
                        if tx
                            .send_event(UserEvent::Minimize(MinimizeEvent::OcclusionRecheck))
                            .is_err()
                        {
                            break;
                        }
                    }
                })
                .abort_handle(),
        );
    }
}
