use std::sync::Arc;
use std::time::Duration;

use sc_app::Change;
use scd_host::{Host, MINIPLAYER_SLICE_KEY};
use scd_miniplayer::{
    BACKDROP_BLUR_MIN_ALPHA, MiniPlayerGameLook, MiniPlayerMode, MonitorRect, ThemeWindowMetrics,
    is_clock_only_key, is_miniplayer_slice_key,
};
use scd_surface::{SurfaceConfig, SurfaceEventSink, SurfaceWindow, WindowMaterial, WindowMode};
use scd_themes::mini_player::WindowMaterialSpec;
use tao::event_loop::{EventLoopProxy, EventLoopWindowTarget};
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;
use tokio::time::{Interval, MissedTickBehavior};

use crate::UserEvent;
use crate::events::MiniPlayerEvent;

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

pub(crate) fn default_metrics(
    mode: MiniPlayerMode,
    look: MiniPlayerGameLook,
) -> ThemeWindowMetrics {
    if mode == MiniPlayerMode::Game && look == MiniPlayerGameLook::Compact {
        ThemeWindowMetrics {
            width: f64::from(scd_miniplayer::GAME_COMPACT_WIDTH),
            height: f64::from(scd_miniplayer::GAME_COMPACT_HEIGHT),
            corner_radius: f64::from(scd_miniplayer::GAME_COMPACT_RADIUS),
            bleed: [0.0; 4],
            material: None,
        }
    } else {
        ThemeWindowMetrics {
            width: f64::from(scd_miniplayer::NORMAL_WIDTH),
            height: f64::from(scd_miniplayer::NORMAL_HEIGHT),
            corner_radius: f64::from(scd_miniplayer::NORMAL_RADIUS),
            bleed: [0.0; 4],
            material: None,
        }
    }
}

pub(crate) fn surface_mode_for(mode: MiniPlayerMode) -> WindowMode {
    match mode {
        MiniPlayerMode::Normal => WindowMode::Normal,
        MiniPlayerMode::Game => WindowMode::OverlayNoFocus,
    }
}

pub(crate) fn surface_material_for(
    solid: bool,
    alpha: f32,
    override_mat: Option<WindowMaterialSpec>,
) -> WindowMaterial {
    if solid || alpha < BACKDROP_BLUR_MIN_ALPHA {
        return WindowMaterial::None;
    }
    match override_mat {
        Some(WindowMaterialSpec::None) => WindowMaterial::None,
        Some(WindowMaterialSpec::Acrylic) => WindowMaterial::Acrylic,
        Some(WindowMaterialSpec::Vibrancy) => WindowMaterial::Vibrancy,
        Some(WindowMaterialSpec::Auto) | None => {
            if cfg!(target_os = "macos") {
                WindowMaterial::Vibrancy
            } else if cfg!(target_os = "windows") {
                WindowMaterial::Acrylic
            } else {
                WindowMaterial::KdeBlur
            }
        }
    }
}

pub(crate) fn monitor_scale_at(
    pt: scd_tray::Point,
    monitors: &[MonitorRect],
    fallback: f64,
) -> f64 {
    let x = f64::from(pt.x);
    let y = f64::from(pt.y);
    monitors
        .iter()
        .find(|m| {
            let s = m.screen;
            x >= s.x && x < s.x + s.width && y >= s.y && y < s.y + s.height
        })
        .or_else(|| monitors.iter().find(|m| m.is_primary))
        .or_else(|| monitors.first())
        .map(|m| m.screen.scale.max(1.0))
        .unwrap_or(fallback.max(1.0))
}

pub(crate) fn logical_to_physical(
    lx: f64,
    ly: f64,
    monitors: &[MonitorRect],
    fallback_scale: f64,
) -> scd_tray::Point {
    let scale = monitors
        .iter()
        .find(|m| {
            let s = m.screen;
            let sc = s.scale.max(1.0);
            let rx = s.x / sc;
            let ry = s.y / sc;
            let rw = s.width / sc;
            let rh = s.height / sc;
            lx >= rx && lx < rx + rw && ly >= ry && ly < ry + rh
        })
        .map(|m| m.screen.scale.max(1.0))
        .unwrap_or(fallback_scale.max(1.0));
    scd_tray::Point {
        x: (lx * scale).round() as i32,
        y: (ly * scale).round() as i32,
    }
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
        .and_then(|s| s.value.get("loggedIn")?.as_bool())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_material_disables_blur_when_solid_or_below_threshold() {
        assert_eq!(surface_material_for(true, 0.8, None), WindowMaterial::None);
        assert_eq!(surface_material_for(false, 0.0, None), WindowMaterial::None);
        assert_eq!(
            surface_material_for(false, 0.15, Some(WindowMaterialSpec::Vibrancy)),
            WindowMaterial::None
        );
        assert_eq!(
            surface_material_for(false, BACKDROP_BLUR_MIN_ALPHA - 0.01, None),
            WindowMaterial::None
        );
        assert_ne!(
            surface_material_for(false, BACKDROP_BLUR_MIN_ALPHA, None),
            WindowMaterial::None
        );
        assert_eq!(
            surface_material_for(false, 0.55, Some(WindowMaterialSpec::None)),
            WindowMaterial::None
        );
    }
}
