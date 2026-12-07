use std::sync::{Arc, mpsc};
use std::time::Duration;

use sc_app::{PortError, Window, WindowState};
use scd_dialogs::{RawParent, WindowRunner};
use scd_host::Host;
use scd_settings::DesktopSettingsHandle;
use tauri::{AppHandle, Manager, WebviewWindow};

use crate::visibility;

pub const MAIN: &str = "main";

const WAIT: Duration = Duration::from_secs(5);

pub fn show(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(window) = handle.get_webview_window(MAIN) else {
            return;
        };
        visibility::set_page_visible(&window, true);
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        report(&handle);
    });
}

pub fn hide(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = handle.get_webview_window(MAIN) {
            let _ = window.hide();
            visibility::set_page_visible(&window, false);
            report(&handle);
        }
    });
}

pub fn hide_to_tray(window: &tauri::Window) {
    let _ = window.hide();
    visibility::set_window_page_visible(window, false);
    report(window.app_handle());
}

pub fn apply_zoom_on(window: &WebviewWindow, host: &Host) {
    let ui_scale = host.app().state::<DesktopSettingsHandle>().get().ui_scale;
    let scale = window.scale_factor().unwrap_or(1.0);
    let dpr = host.boot().main_dpr().unwrap_or(scale);
    let zoom = scd_boot::zoom::main_zoom(ui_scale, scale, dpr);
    let _ = window.set_zoom(zoom);
}

pub fn apply_zoom(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let (Some(host), Some(window)) =
            (handle.try_state::<Host>(), handle.get_webview_window(MAIN))
        {
            apply_zoom_on(&window, &host);
        }
    });
}

pub fn set_title(app: &AppHandle, title: String) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = handle.get_webview_window(MAIN) {
            let _ = window.set_title(&title);
        }
    });
}

pub fn report(app: &AppHandle) {
    let (Some(host), Some(window)) = (app.try_state::<Host>(), app.get_webview_window(MAIN)) else {
        return;
    };
    let shown = window.is_visible().unwrap_or(true) && !window.is_minimized().unwrap_or(false);
    host.set_window(WindowState {
        visible: shown,
        focused: window.is_focused().unwrap_or(false),
        fullscreen: window.is_fullscreen().unwrap_or(false),
    });
    host.set_surface(MAIN, shown);
}

pub struct MainWindow {
    app: AppHandle,
}

impl MainWindow {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }

    pub fn dialog_runner(&self) -> WindowRunner {
        let app = self.app.clone();
        Arc::new(move |op| {
            let handle = app.clone();
            app.run_on_main_thread(move || {
                let parent = handle
                    .get_webview_window(MAIN)
                    .and_then(|window| RawParent::from_window(&window));
                op(parent);
            })
            .map_err(|error| error.to_string())
        })
    }

    fn on_main_thread<T: Send + 'static>(
        &self,
        op: impl FnOnce(WebviewWindow) -> tauri::Result<T> + Send + 'static,
    ) -> Result<T, PortError> {
        let (done, result) = mpsc::channel();
        let app = self.app.clone();
        self.app
            .run_on_main_thread(move || {
                let outcome = app
                    .get_webview_window(MAIN)
                    .ok_or(tauri::Error::WindowNotFound)
                    .and_then(op);
                let _ = done.send(outcome);
            })
            .map_err(failed)?;
        result
            .recv_timeout(WAIT)
            .map_err(|_| PortError::new("the window did not answer"))?
            .map_err(failed)
    }
}

fn failed(error: tauri::Error) -> PortError {
    PortError::new(error.to_string())
}

impl Window for MainWindow {
    fn minimize(&self) -> Result<(), PortError> {
        let app = self.app.clone();
        self.on_main_thread(move |window| {
            let result = window.minimize();
            if result.is_ok() {
                visibility::set_page_visible(&window, false);
                report(&app);
            }
            result
        })
    }

    fn toggle_maximize(&self) -> Result<(), PortError> {
        self.on_main_thread(|window| {
            if window.is_maximized()? {
                window.unmaximize()
            } else {
                window.maximize()
            }
        })
    }

    fn close(&self) -> Result<(), PortError> {
        self.on_main_thread(|window| window.close())
    }

    fn start_drag(&self) -> Result<(), PortError> {
        self.on_main_thread(|window| window.start_dragging())
    }

    fn set_fullscreen(&self, fullscreen: bool) -> Result<(), PortError> {
        self.on_main_thread(move |window| window.set_fullscreen(fullscreen))
    }

    fn is_fullscreen(&self) -> Result<bool, PortError> {
        self.on_main_thread(|window| window.is_fullscreen())
    }
}
