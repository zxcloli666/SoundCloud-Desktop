#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod main_window;
mod pay_page;

use std::sync::Arc;

use sc_diag_app::BootConfig;
use scd_host::{Host, Setup};
use scd_tray::{CloseDecision, TrayShellEvent};
use tauri::webview::NewWindowResponse;
use tauri::{DragDropEvent, Manager, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tokio::sync::broadcast::error::RecvError;

use main_window::{MAIN, MainWindow};
use pay_page::PayPage;

#[cfg(target_os = "linux")]
const WINDOW_ICON_SIZE: u32 = 256;

fn main() {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let args: Vec<String> = std::env::args().collect();
    let mut setup = Setup::installed().expect("failed to resolve app directories");
    match sc_diag_app::boot(BootConfig::new(
        setup.data_dir.clone(),
        setup.log_dir.clone(),
        env!("CARGO_PKG_VERSION"),
    )) {
        Ok(sink) => setup.diag.log_sink = Some(sink),
        Err(error) => eprintln!("[Diagnostics] {error}"),
    }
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
            setup.pay.window = Some(Arc::new(PayPage::new(app.handle().clone())));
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
                host.attach_window_icon(hwnd.0 as isize);
                host.attach_badge(hwnd.0 as isize);
                host.attach_media_keys(hwnd.0 as isize);
            }
            #[cfg(target_os = "linux")]
            follow_linux_window_icon(app.handle().clone(), &main, &host);
            #[cfg(not(any(windows, target_os = "linux")))]
            let _ = main;
            let mut focus = host.focus_requests();
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                while let Ok(()) | Err(RecvError::Lagged(_)) = focus.recv().await {
                    main_window::show(&handle);
                }
            });
            let mut title = host.window_title();
            let title_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                while title.changed().await.is_ok() {
                    let text = title.borrow_and_update().clone();
                    main_window::set_title(&title_handle, text);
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
            main_window::report(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != MAIN {
                return;
            }
            match event {
                WindowEvent::CloseRequested { api, .. } => {
                    match window.app_handle().state::<Host>().request_close() {
                        CloseDecision::HideToTray => {
                            api.prevent_close();
                            let _ = window.hide();
                            main_window::report(window.app_handle());
                        }
                        CloseDecision::Ask => {
                            api.prevent_close();
                        }
                        CloseDecision::Quit => {
                            window.app_handle().exit(0);
                        }
                    }
                }
                WindowEvent::Focused(_) | WindowEvent::Resized(_) => {
                    main_window::report(window.app_handle());
                }
                WindowEvent::DragDrop(drag) => {
                    let host = window.app_handle().state::<Host>();
                    match drag {
                        DragDropEvent::Enter { paths, .. } => host.drag_enter(paths),
                        DragDropEvent::Leave => host.drag_leave(),
                        DragDropEvent::Drop { paths, .. } => host.drop_paths(paths.clone()),
                        _ => {}
                    }
                }
                _ => {}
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

#[cfg(target_os = "linux")]
fn follow_linux_window_icon(app: tauri::AppHandle, window: &tauri::WebviewWindow, host: &Host) {
    let icon_handle = host.app_icon().clone();
    let initial = icon_handle.state();
    apply_linux_window_icon(window, icon_handle.icon_rgba(WINDOW_ICON_SIZE));
    let mut last_version = initial.version;
    let mut bus = host.app().store().bus().subscribe();
    tauri::async_runtime::spawn(async move {
        loop {
            match bus.recv().await {
                Ok(sc_app::Change::Slice(slice)) if &*slice.key == sc_app_icon::STATE_KEY => {}
                Ok(_) => continue,
                Err(RecvError::Closed) => return,
                Err(RecvError::Lagged(_)) => {}
            }
            let next_version = icon_handle.state().version;
            if next_version != last_version {
                last_version = next_version;
                let rgba = icon_handle.icon_rgba(WINDOW_ICON_SIZE);
                let target = app.clone();
                let _ = app.run_on_main_thread(move || {
                    if let Some(window) = target.get_webview_window(MAIN) {
                        apply_linux_window_icon(&window, rgba);
                    }
                });
            }
        }
    });
}

#[cfg(target_os = "linux")]
fn apply_linux_window_icon(window: &tauri::WebviewWindow, icon: sc_app_icon::IconRgba) {
    let image = tauri::image::Image::new_owned(icon.rgba, icon.width, icon.height);
    let _ = window.set_icon(image);
}
