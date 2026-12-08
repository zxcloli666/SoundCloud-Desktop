use std::sync::Arc;
use std::time::Duration;

use sc_app::Change;
use scd_host::Host;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use scd_surface::{SurfaceConfig, SurfaceEventSink, SurfaceWindow, WindowMaterial};
#[cfg(any(target_os = "macos", target_os = "windows"))]
use scd_tray::{TRAY_MENU_INITIAL_HEIGHT, tray_menu_width};
use scd_tray::{is_clock_only_key, is_menu_slice_key};
use tao::event_loop::EventLoopProxy;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use tao::event_loop::EventLoopWindowTarget;
#[cfg(target_os = "macos")]
use tao::platform::macos::WindowExtMacOS;
#[cfg(windows)]
use tao::platform::windows::WindowExtWindows;
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;
use tokio::time::{Interval, MissedTickBehavior};

use crate::UserEvent;
use crate::events::TrayMenuEvent;

const CLOCK_TICK_MS: u64 = 250;
const SLEEP_TICK_MS: u64 = 1000;

pub(crate) fn spawn_menu_watcher(
    proxy: EventLoopProxy<UserEvent>,
    host: Arc<Host>,
    runtime: &Handle,
    playing: bool,
    live_sleep: bool,
) -> AbortHandle {
    let mut bus = host.app().store().bus().subscribe();
    let store = host.app().store().clone();
    runtime
        .spawn(async move {
            let mut clock_iv = playing.then(|| make_interval(CLOCK_TICK_MS));
            let mut sleep_iv = live_sleep.then(|| make_interval(SLEEP_TICK_MS));

            loop {
                tokio::select! {
                    biased;
                    msg = bus.recv() => {
                        match msg {
                            Ok(Change::Slice(slice)) if is_clock_only_key(&slice.key) => {
                                if !send(&proxy, TrayMenuEvent::ClockTick) {
                                    return;
                                }
                            }
                            Ok(Change::Slice(slice)) if is_menu_slice_key(&slice.key) => {
                                sync_timers(&store, &mut clock_iv, &mut sleep_iv);
                                if !send(&proxy, TrayMenuEvent::SliceChanged) {
                                    return;
                                }
                            }
                            Ok(_) => {}
                            Err(RecvError::Closed) => return,
                            Err(RecvError::Lagged(_)) => {
                                sync_timers(&store, &mut clock_iv, &mut sleep_iv);
                                if !send(&proxy, TrayMenuEvent::SliceChanged) {
                                    return;
                                }
                            }
                        }
                    }
                    _ = tick_opt(&mut clock_iv), if clock_iv.is_some() => {
                        if !send(&proxy, TrayMenuEvent::ClockTick) {
                            return;
                        }
                    }
                    _ = tick_opt(&mut sleep_iv), if sleep_iv.is_some() => {
                        if !send(&proxy, TrayMenuEvent::SleepTick) {
                            return;
                        }
                    }
                }
            }
        })
        .abort_handle()
}

fn send(proxy: &EventLoopProxy<UserEvent>, ev: TrayMenuEvent) -> bool {
    proxy.send_event(UserEvent::TrayMenu(ev)).is_ok()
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

fn sync_timers(
    store: &sc_app::Store,
    clock_iv: &mut Option<Interval>,
    sleep_iv: &mut Option<Interval>,
) {
    let playing = store_is_playing(store);
    if playing && clock_iv.is_none() {
        *clock_iv = Some(make_interval(CLOCK_TICK_MS));
    } else if !playing {
        *clock_iv = None;
    }
    let live_sleep = store_has_live_sleep(store);
    if live_sleep && sleep_iv.is_none() {
        *sleep_iv = Some(make_interval(SLEEP_TICK_MS));
    } else if !live_sleep {
        *sleep_iv = None;
    }
}

fn store_is_playing(store: &sc_app::Store) -> bool {
    let logged_in = store
        .get("auth.session")
        .and_then(|s| s.value.get("loggedIn")?.as_bool())
        .unwrap_or(false);
    if !logged_in {
        return false;
    }
    store
        .get("player.now")
        .and_then(|s| s.value.get("playing")?.as_bool())
        .unwrap_or(false)
}

fn store_has_live_sleep(store: &sc_app::Store) -> bool {
    let Some(slice) = store.get("ui.activity") else {
        return false;
    };
    let Some(items) = slice.value.get("items").and_then(|v| v.as_array()) else {
        return false;
    };
    items.iter().any(|item| {
        item.get("kind").and_then(|v| v.as_str()) == Some("sleep")
            && item.get("sleepKind").and_then(|v| v.as_str()) == Some("time")
            && item.get("sleepEndsAt").and_then(|v| v.as_u64()).is_some()
    })
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub(crate) fn create_and_attach_surface(
    target: &EventLoopWindowTarget<UserEvent>,
    proxy: &EventLoopProxy<UserEvent>,
    host: &Host,
) -> Option<SurfaceWindow> {
    let sink_proxy = proxy.clone();
    let sink: SurfaceEventSink = Arc::new(move |ev| {
        sink_proxy
            .send_event(UserEvent::TrayMenu(TrayMenuEvent::Surface(ev)))
            .is_ok()
    });
    let material = if cfg!(target_os = "windows") {
        WindowMaterial::Acrylic
    } else {
        WindowMaterial::None
    };
    let dark = host.themes().look().scheme != scd_themes::look::ResolvedScheme::White;
    let cfg = SurfaceConfig {
        title: "Tray Menu".to_owned(),
        width: tray_menu_width(),
        height: TRAY_MENU_INITIAL_HEIGHT,
        material,
        skip_taskbar: true,
        resizable: false,
        visible: false,
        dark,
        corner_radius: if cfg!(target_os = "macos") { 16.0 } else { 8.0 },
        ..SurfaceConfig::default()
    };
    let mut surface = SurfaceWindow::new_with_sink(target, sink, cfg).ok()?;
    surface.enable_canvas_input(true);
    let vis_proxy = proxy.clone();
    let on_vis = Arc::new(move |visible| {
        let _ = vis_proxy.send_event(UserEvent::TrayMenu(TrayMenuEvent::Visibility(visible)));
    });
    attach_handle(&surface, host, on_vis);
    Some(surface)
}

#[cfg(target_os = "macos")]
fn attach_handle(surface: &SurfaceWindow, host: &Host, on_vis: scd_tray::VisibilityCallback) {
    let ns_window = surface.window().ns_window();
    if !ns_window.is_null() {
        host.attach_tray_menu_with_callback(ns_window as isize, on_vis);
    }
}

#[cfg(windows)]
fn attach_handle(surface: &SurfaceWindow, host: &Host, on_vis: scd_tray::VisibilityCallback) {
    let hwnd = surface.window().hwnd();
    if hwnd != 0 {
        host.attach_tray_menu_with_callback(hwnd, on_vis);
    }
}
