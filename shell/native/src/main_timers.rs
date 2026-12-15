use std::time::Duration;

use tao::event_loop::EventLoopProxy;
use tokio::runtime::Handle;
use tokio::task::AbortHandle;

use crate::UserEvent;
use crate::main_window::MainWindowHost;
use crate::minimize::{
    MINIMIZE_UNLOAD_DELAY, MinimizeEvent, RESTORE_SWAP_FALLBACK, SNAPSHOT_CAPTURE_TIMEOUT,
};
use crate::snapshot::PlatformSnapshotLayer;

impl MainWindowHost {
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

    pub(crate) fn start_capture(
        &mut self,
        seq: u64,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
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

    pub(crate) fn arm_unload_timer(
        &mut self,
        seq: u64,
        proxy: &EventLoopProxy<UserEvent>,
        runtime: &Handle,
    ) {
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
