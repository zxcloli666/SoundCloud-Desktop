use std::sync::Arc;
use std::time::Duration;

use sc_app::Change;
use scd_host::{Host, MINIPLAYER_SLICE_KEY};
use scd_miniplayer::{
    MiniPlayerMode, ThemeWindowMetrics, is_clock_only_key, is_miniplayer_slice_key,
};
use scd_surface::{SurfaceConfig, SurfaceEventSink, SurfaceWindow, WindowMode};
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;
use tokio::time::{Interval, MissedTickBehavior};

use crate::UserEvent;
use crate::events::MiniPlayerEvent;
use crate::miniplayer_metrics::surface_material_for;

const CLOCK_TICK_MS: u64 = 250;

pub(crate) fn spawn_miniplayer_commands(
    proxy: EventLoopProxy<UserEvent>,
    host: Arc<Host>,
    runtime: &Handle,
) {
    let mut rx = host.miniplayer().subscribe();
    runtime.spawn(async move {
        loop {
            match rx.recv().await {
                Ok(cmd) => {
                    if !send(&proxy, MiniPlayerEvent::Command(cmd)) {
                        return;
                    }
                }
                Err(RecvError::Lagged(_)) => {
                    if !send(
                        &proxy,
                        MiniPlayerEvent::Command(scd_host::MiniPlayerCommand::Sync),
                    ) {
                        return;
                    }
                }
                Err(RecvError::Closed) => return,
            }
        }
    });
}

pub(crate) fn spawn_miniplayer_watcher(
    proxy: EventLoopProxy<UserEvent>,
    host: Arc<Host>,
    runtime: &Handle,
    playing: bool,
) -> AbortHandle {
    let mut bus = host.app().store().bus().subscribe();
    let store = host.app().store().clone();
    runtime
        .spawn(async move {
            let mut clock_iv = playing.then(|| make_interval(CLOCK_TICK_MS));
            loop {
                tokio::select! {
                    biased;
                    msg = bus.recv() => {
                        match msg {
                            Ok(Change::Slice(slice)) if is_clock_only_key(&slice.key) => {
                                if !send(&proxy, MiniPlayerEvent::ClockTick) {
                                    return;
                                }
                            }
                            Ok(Change::Slice(slice))
                                if is_miniplayer_slice_key(&slice.key)
                                    || &*slice.key == MINIPLAYER_SLICE_KEY =>
                            {
                                sync_clock_timer(&store, &mut clock_iv);
                                if !send(&proxy, MiniPlayerEvent::SliceChanged) {
                                    return;
                                }
                            }
                            Ok(_) => {}
                            Err(RecvError::Closed) => return,
                            Err(RecvError::Lagged(_)) => {
                                sync_clock_timer(&store, &mut clock_iv);
                                if !send(&proxy, MiniPlayerEvent::SliceChanged) {
                                    return;
                                }
                            }
                        }
                    }
                    _ = tick_opt(&mut clock_iv), if clock_iv.is_some() => {
                        if !send(&proxy, MiniPlayerEvent::ClockTick) {
                            return;
                        }
                    }
                }
            }
        })
        .abort_handle()
}

pub(crate) fn create_miniplayer_surface(
    target: &EventLoopWindowTarget<UserEvent>,
    proxy: &EventLoopProxy<UserEvent>,
    host: &Host,
    mode: MiniPlayerMode,
    metrics: ThemeWindowMetrics,
    solid: bool,
    alpha: f32,
) -> Option<SurfaceWindow> {
    let sink_proxy = proxy.clone();
    let sink: SurfaceEventSink = Arc::new(move |ev| {
        sink_proxy
            .send_event(UserEvent::MiniPlayer(MiniPlayerEvent::Surface(ev)))
            .is_ok()
    });
    let dark = host.themes().look().scheme != scd_themes::look::ResolvedScheme::White;
    let cfg = SurfaceConfig {
        title: "SoundCloud Mini Player".to_owned(),
        width: metrics.width,
        height: metrics.height,
        mode: WindowMode::Normal,
        material: surface_material_for(solid, alpha, metrics.material),
        click_through: false,
        always_on_top: true,
        skip_taskbar: true,
        resizable: false,
        visible: false,
        dark,
        corner_radius: metrics.corner_radius,
        ..SurfaceConfig::default()
    };
    let mut surface = match SurfaceWindow::new_with_sink(target, sink, cfg) {
        Ok(s) => s,
        Err(error) => {
            tracing::warn!(%error, "native mini-player surface failed to create");
            return None;
        }
    };
    surface.set_effect_insets(
        metrics.bleed[0],
        metrics.bleed[1],
        metrics.bleed[2],
        metrics.bleed[3],
    );
    let caps = surface.capabilities();
    host.miniplayer()
        .set_on_top_capability(caps.on_top_no_focus, caps.on_top_unavailable_reason);
    if mode == MiniPlayerMode::Game && caps.on_top_no_focus {
        let _ = surface.set_mode(WindowMode::OverlayNoFocus);
    }
    Some(surface)
}

fn send(proxy: &EventLoopProxy<UserEvent>, ev: MiniPlayerEvent) -> bool {
    proxy.send_event(UserEvent::MiniPlayer(ev)).is_ok()
}

fn make_interval(ms: u64) -> Interval {
    let dur = Duration::from_millis(ms);
    let mut iv = tokio::time::interval_at(tokio::time::Instant::now() + dur, dur);
    iv.set_missed_tick_behavior(MissedTickBehavior::Skip);
    iv
}

async fn tick_opt(slot: &mut Option<Interval>) {
    if let Some(iv) = slot.as_mut() {
        iv.tick().await;
    }
}

fn sync_clock_timer(store: &sc_app::Store, clock_iv: &mut Option<Interval>) {
    let logged_in = store
        .get("auth.session")
        .and_then(|s| s.value.get("logged_in")?.as_bool())
        .unwrap_or(false);
    let playing = logged_in
        && store
            .get("player.now")
            .and_then(|s| s.value.get("playing")?.as_bool())
            .unwrap_or(false);
    if playing && clock_iv.is_none() {
        *clock_iv = Some(make_interval(CLOCK_TICK_MS));
    } else if !playing {
        *clock_iv = None;
    }
}
