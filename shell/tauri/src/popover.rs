use std::sync::atomic::{AtomicU64, Ordering};

use scd_host::Host;
use scd_tray::{POPOVER_H, POPOVER_LABEL, POPOVER_W, PopoverTrigger, ToggleDecision, TrayAnchor};
use tauri::{AppHandle, Manager, Url, Window, WindowEvent};

use crate::flyout::{self, FlyoutSpec};
use crate::main_window::MAIN;

const SPEC: FlyoutSpec<'static> = FlyoutSpec {
    label: POPOVER_LABEL,
    title: "Mini Player",
    width: POPOVER_W,
    height: POPOVER_H,
    always_on_top: true,
};

static LAST_DPR_BITS: AtomicU64 = AtomicU64::new(0);

pub fn toggle(app: &AppHandle, anchor: TrayAnchor, trigger: PopoverTrigger) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(host) = handle.try_state::<Host>() else {
            return;
        };
        let existing = handle.get_webview_window(POPOVER_LABEL);
        let visible = existing
            .as_ref()
            .is_some_and(|window| window.is_visible().unwrap_or(false));
        let main = handle.get_webview_window(MAIN);
        let (screens, primary) = existing
            .as_ref()
            .or(main.as_ref())
            .map(flyout::screens)
            .unwrap_or_default();

        match host
            .tray()
            .decide_popover_toggle(visible, &anchor, trigger, &screens, primary)
        {
            ToggleDecision::Hide => {
                if flyout::hide_if_visible(&handle, POPOVER_LABEL) {
                    host.tray().mark_popover_hidden();
                }
            }
            ToggleDecision::Debounced => {
                host.tray().set_popover_open(visible);
            }
            ToggleDecision::Show(mut point) => {
                let window = match existing {
                    Some(window) => window,
                    None => {
                        let Ok(mut url) = host.issue_tray_url().parse::<Url>() else {
                            return;
                        };
                        url.set_query(Some("surface=popover"));
                        let Some(window) = flyout::get_or_create(
                            &handle,
                            SPEC,
                            url,
                            host.opener(),
                            host.navigation_policy(),
                        ) else {
                            return;
                        };
                        window
                    }
                };
                if point.is_none() {
                    let (fresh_screens, fresh_primary) = flyout::screens(&window);
                    point = host
                        .tray()
                        .place_popover(&anchor, &fresh_screens, fresh_primary);
                }
                flyout::show_at(&window, point, SPEC.always_on_top);
                host.tray().set_popover_open(true);
                if let Some(dpr) = stored_dpr() {
                    flyout::apply_dpr_zoom(&window, dpr);
                }
            }
        }
    });
}

pub fn hide(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if flyout::hide_if_visible(&handle, POPOVER_LABEL)
            && let Some(host) = handle.try_state::<Host>()
        {
            host.tray().mark_popover_hidden();
        }
    });
}

pub fn start_drag(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        flyout::start_drag(&handle, POPOVER_LABEL);
    });
}

pub fn report_dpr(app: &AppHandle, dpr: f64) {
    LAST_DPR_BITS.store(dpr.to_bits(), Ordering::Relaxed);
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = handle.get_webview_window(POPOVER_LABEL) {
            flyout::apply_dpr_zoom(&window, dpr);
        }
    });
}

pub fn handle_window_event(window: &Window, event: &WindowEvent) {
    match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide(window.app_handle());
        }
        WindowEvent::Moved(pos) => {
            if window.is_visible().unwrap_or(false)
                && let Some(host) = window.app_handle().try_state::<Host>()
            {
                host.tray().record_popover_move(pos.x, pos.y);
            }
        }
        WindowEvent::ScaleFactorChanged { .. } => {
            if let Some(dpr) = stored_dpr()
                && let Some(webview) = window.get_webview_window(POPOVER_LABEL)
            {
                flyout::apply_dpr_zoom(&webview, dpr);
            }
        }
        WindowEvent::Destroyed => {
            if let Some(host) = window.app_handle().try_state::<Host>() {
                host.drop_surface("popover");
            }
        }
        _ => {}
    }
}

fn stored_dpr() -> Option<f64> {
    let bits = LAST_DPR_BITS.load(Ordering::Relaxed);
    if bits == 0 {
        return None;
    }
    let value = f64::from_bits(bits);
    (value.is_finite() && value > 0.0).then_some(value)
}
