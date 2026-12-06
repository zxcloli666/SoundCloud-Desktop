#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod flyout;
mod follow;
mod main_window;
mod pay_page;
mod popover;
mod tray_menu;
mod visibility;
#[cfg(windows)]
mod webview2;

use std::sync::Arc;

use sc_diag_app::BootConfig;
use scd_boot::BootState;
use scd_host::{Host, Setup};
use scd_tray::{CloseDecision, POPOVER_LABEL, TRAY_MENU_LABEL};
use tauri::webview::NewWindowResponse;
use tauri::{DragDropEvent, Manager, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use main_window::{MAIN, MainWindow};
use pay_page::PayPage;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut boot = BootState::init_early(args.clone());
    let mut setup = Setup::installed().expect("failed to resolve app directories");
    boot.apply_render_mode(&setup.data_dir);

    match sc_diag_app::boot(BootConfig::new(
        setup.data_dir.clone(),
        setup.log_dir.clone(),
        env!("CARGO_PKG_VERSION"),
    )) {
        Ok(sink) => setup.diag.log_sink = Some(sink),
        Err(error) => eprintln!("[Diagnostics] {error}"),
    }
    boot.log_deferred();
    let _ = rustls::crypto::ring::default_provider().install_default();

    match setup.acquire_instance(&args) {
        Ok(true) => {}
        Ok(false) => return,
        Err(error) => panic!("single instance failed: {error}"),
    }
    let _ = scd_boot::webview_data::wipe_before_launch(
        &setup.cache_dir,
        &setup.local_data_dir,
        dirs::home_dir().as_deref(),
        Setup::app_identifier(),
    );
    #[cfg(windows)]
    webview2::exit_if_runtime_missing();

    setup.boot = boot;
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
            let mut url: Url = host.issue_url().parse()?;
            url.set_query(Some("surface=main"));
            let nav_opener = host.opener();
            let nav_policy = host.navigation_policy();
            let popup_opener = nav_opener.clone();
            let popup_policy = nav_policy.clone();
            let built = WebviewWindowBuilder::new(app, MAIN, WebviewUrl::External(url))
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
                .build();
            let main = match built {
                Ok(window) => {
                    #[cfg(windows)]
                    if window.inner_size().is_err() {
                        webview2::exit_with_runtime_error();
                    }
                    window
                }
                Err(error) => {
                    #[cfg(windows)]
                    {
                        tracing::error!(%error, "main webview window failed to build");
                        webview2::exit_with_runtime_error();
                    }
                    #[cfg(not(windows))]
                    return Err(error.into());
                }
            };
            if host.starts_hidden() {
                visibility::set_page_visible(&main, false);
            }
            main_window::apply_zoom_on(&main, &host);
            #[cfg(windows)]
            if let Ok(hwnd) = main.hwnd() {
                host.attach_taskbar(hwnd.0 as isize);
                host.attach_window_icon(hwnd.0 as isize);
                host.attach_badge(hwnd.0 as isize);
                host.attach_media_keys(hwnd.0 as isize);
            }
            #[cfg(target_os = "linux")]
            follow::follow_linux_window_icon(app.handle().clone(), &main, &host);
            tray_menu::prepare(app.handle(), &host);
            follow::spawn_listeners(app.handle(), &host);
            app.manage(host);
            main_window::report(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == POPOVER_LABEL {
                popover::handle_window_event(window, event);
                return;
            }
            if window.label() == TRAY_MENU_LABEL {
                tray_menu::handle_window_event(window, event);
                return;
            }
            if window.label() != MAIN {
                return;
            }
            match event {
                WindowEvent::CloseRequested { api, .. } => {
                    match window.app_handle().state::<Host>().request_close() {
                        CloseDecision::HideToTray => {
                            api.prevent_close();
                            main_window::hide_to_tray(window);
                        }
                        CloseDecision::Ask => {
                            api.prevent_close();
                        }
                        CloseDecision::Quit => {
                            window.app_handle().exit(0);
                        }
                    }
                }
                WindowEvent::Focused(focused) => {
                    visibility::on_main_focus(window, *focused);
                    main_window::report(window.app_handle());
                }
                WindowEvent::Resized(size) => {
                    visibility::sync_main(window, Some(size));
                    main_window::report(window.app_handle());
                }
                WindowEvent::Moved(_) => {
                    visibility::sync_main(window, None);
                    main_window::report(window.app_handle());
                }
                WindowEvent::Destroyed => {
                    if let Some(host) = window.app_handle().try_state::<Host>() {
                        host.drop_surface(MAIN);
                    }
                }
                WindowEvent::ScaleFactorChanged { .. } => {
                    main_window::apply_zoom(window.app_handle());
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

    app.run(|app, event| match event {
        tauri::RunEvent::Exit => {
            if let Some(host) = app.try_state::<Host>() {
                host.shutdown_for_exit(visibility::pages_hidden(app));
            }
        }
        #[cfg(target_os = "macos")]
        tauri::RunEvent::Opened { urls } => {
            let raw: Vec<String> = urls.into_iter().map(String::from).collect();
            app.state::<Host>().open_urls(&raw);
        }
        #[cfg(target_os = "macos")]
        tauri::RunEvent::Reopen {
            has_visible_windows: false,
            ..
        } => main_window::show(app),
        _ => {}
    });
}
