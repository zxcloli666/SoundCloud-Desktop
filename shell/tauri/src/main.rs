#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod main_window;

use std::sync::Arc;

use scd_host::{Host, Setup};
use scd_tray::{CloseDecision, TrayShellEvent};
use tauri::webview::NewWindowResponse;
use tauri::{Manager, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tokio::sync::broadcast::error::RecvError;

use main_window::{MAIN, MainWindow};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut setup = Setup::installed().expect("failed to resolve app directories");
    match setup.acquire_instance(&args) {
        Ok(true) => {}
        Ok(false) => return,
        Err(error) => panic!("single instance failed: {error}"),
    }
    let mut setup = Some(setup);
    let app = tauri::Builder::default()
        .setup(move |app| {
            let mut setup = setup.take().expect("setup runs once");
            let main_handle = app.handle().clone();
            setup.on_main_thread(move |job| {
                let _ = main_handle.run_on_main_thread(job);
            });
            let window = Arc::new(MainWindow::new(app.handle().clone()));
            setup.dialogs.window = Some(window.dialog_runner());
            let dev_ui = std::env::var("SCD_DEV_UI").ok();
            let host =
                tauri::async_runtime::block_on(Host::start(setup, window, dev_ui.as_deref()))?;
            let url: Url = host.issue_url().parse()?;
            let nav_opener = host.opener();
            let nav_policy = host.navigation_policy();
            let popup_opener = nav_opener.clone();
            let popup_policy = nav_policy.clone();
            let main = WebviewWindowBuilder::new(app, MAIN, WebviewUrl::External(url))
                .title("SoundCloud Desktop")
                .inner_size(1200.0, 800.0)
                .min_inner_size(800.0, 470.0)
                .decorations(false)
                .visible(!host.starts_hidden())
                .on_navigation(move |url| nav_opener.handle_navigation(&nav_policy, url.as_str()))
                .on_new_window(move |url, _| {
                    popup_opener.handle_new_window(&popup_policy, url.as_str());
                    NewWindowResponse::Deny
                })
                .build()?;
            #[cfg(windows)]
            if let Ok(hwnd) = main.hwnd() {
                host.attach_taskbar(hwnd.0 as isize);
            }
            #[cfg(not(windows))]
            let _ = main;
            let mut focus = host.focus_requests();
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                while let Ok(()) | Err(RecvError::Lagged(_)) = focus.recv().await {
                    main_window::show(&handle);
                }
            });
            let mut tray_events = host.tray_events();
            let tray_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    match tray_events.recv().await {
                        Ok(TrayShellEvent::ShowWindow) => main_window::show(&tray_handle),
                        Ok(TrayShellEvent::Quit) => {
                            tray_handle.exit(0);
                            return;
                        }
                        Ok(TrayShellEvent::TogglePopover { .. })
                        | Ok(TrayShellEvent::HidePopover)
                        | Ok(TrayShellEvent::AskClose)
                        | Err(RecvError::Lagged(_)) => {}
                        Err(RecvError::Closed) => return,
                    }
                }
            });
            app.manage(host);
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != MAIN {
                return;
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                match window.app_handle().state::<Host>().request_close() {
                    CloseDecision::HideToTray => {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                    CloseDecision::Ask => {
                        api.prevent_close();
                    }
                    CloseDecision::Quit => {
                        window.app_handle().exit(0);
                    }
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("the tauri shell failed");

    app.run(|app, event| {
        #[cfg(target_os = "macos")]
        match event {
            tauri::RunEvent::Opened { urls } => {
                let raw: Vec<String> = urls.into_iter().map(String::from).collect();
                app.state::<Host>().open_urls(&raw);
            }
            tauri::RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } => main_window::show(app),
            _ => {}
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (app, event);
    });
}
