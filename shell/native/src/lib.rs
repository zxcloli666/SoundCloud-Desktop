pub mod config;
mod events;
mod follow;
pub mod icons;
mod load_error;
mod load_error_scene;
mod main_events;
mod main_minimize;
mod main_occlusion;
mod main_restore;
mod main_timers;
mod main_window;
#[cfg(target_os = "macos")]
mod menu;
pub mod minimize;
mod miniplayer;
mod miniplayer_assets;
mod miniplayer_drag;
mod miniplayer_input;
mod miniplayer_metrics;
mod miniplayer_paint;
mod miniplayer_watch;
mod paint_timer;
mod pay_page;
mod pay_visit;
mod shell_state;
mod snapshot;
#[cfg(target_os = "windows")]
mod taskbar_icons_windows;
#[cfg(target_os = "windows")]
mod taskbar_windows;
#[cfg(any(target_os = "macos", target_os = "windows"))]
mod tray_menu;
#[cfg(target_os = "linux")]
#[path = "tray_menu_linux.rs"]
mod tray_menu;
#[cfg(any(target_os = "macos", target_os = "windows"))]
mod tray_menu_paint;
#[cfg(any(target_os = "macos", target_os = "windows"))]
mod tray_menu_watch;
mod visibility;
mod webview;
#[cfg(windows)]
pub mod webview2;
pub mod window_bounds;
mod window_port;

use std::sync::Arc;

use scd_host::{Host, Setup};
use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder};

#[cfg(target_os = "linux")]
use tao::platform::unix::EventLoopBuilderExtUnix;

pub(crate) use crate::events::UserEvent;
use crate::main_window::MainWindowHost;
use crate::pay_page::PayPage;
use crate::shell_state::ShellWindows;
use crate::window_port::MainWindowPort;

#[derive(Default)]
pub struct RunOptions {
    pub dev_ui: Option<String>,
    pub print_url: bool,
}

pub fn run(mut setup: Setup, options: RunOptions) -> Result<(), String> {
    #[cfg(windows)]
    set_windows_app_user_model_id(Setup::app_identifier());

    let data_dir = setup.data_dir.clone();
    let local_data_dir = setup.local_data_dir.clone();
    let cache_dir = setup.cache_dir.clone();
    let log_dir = setup.log_dir.clone();

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("tokio runtime failed: {error}"))?;

    let mut loop_builder = EventLoopBuilder::<UserEvent>::with_user_event();
    #[cfg(target_os = "linux")]
    loop_builder.with_app_id(linux_app_id());
    let event_loop = loop_builder.build();
    let proxy = event_loop.create_proxy();

    #[cfg(target_os = "macos")]
    let _menu = menu::install();

    let main_dispatch = proxy.clone();
    setup.on_main_thread(move |job| {
        let _ = main_dispatch.send_event(UserEvent::MainThread(job));
    });

    let window_port = Arc::new(MainWindowPort::new(proxy.clone()));
    setup.dialogs.window = Some(window_port.dialog_runner());
    setup.pay.window = Some(Arc::new(PayPage::new(proxy.clone())));
    setup.mobile_sync.window = Some(Arc::new(scd_mobile_sync::TaoWindowPort::new(
        proxy.clone(),
        UserEvent::MobileSync,
    )));

    let host = Arc::new(
        runtime
            .block_on(Host::start(setup, window_port, options.dev_ui.as_deref()))
            .map_err(|error| error.to_string())?,
    );

    let mut web_context = webview::web_context_for_dirs(&cache_dir, &local_data_dir);
    let mut windows = ShellWindows::new(&data_dir);
    let rt_handle = runtime.handle().clone();
    let print_url = options.print_url;

    event_loop.run(move |event, target, control_flow| {
        *control_flow = ControlFlow::Wait;
        #[cfg(target_os = "macos")]
        let _keep_menu = &_menu;

        match event {
            Event::NewEvents(StartCause::Init) => {
                if windows.main.is_none() {
                    match MainWindowHost::create(
                        target,
                        &mut web_context,
                        &host,
                        &proxy,
                        &rt_handle,
                        &data_dir,
                        log_dir.clone(),
                    ) {
                        Ok(window) => {
                            windows.main = Some(window);
                            follow::spawn_listeners(&proxy, &host, &rt_handle);
                            if print_url {
                                println!("{}", host.issue_url());
                            }
                        }
                        Err(error) => {
                            tracing::error!(%error, "main webview window failed to build");
                            #[cfg(windows)]
                            webview2::exit_with_runtime_error();
                            #[cfg(not(windows))]
                            {
                                *control_flow = ControlFlow::Exit;
                            }
                        }
                    }
                }
            }
            Event::WindowEvent {
                window_id, event, ..
            } => {
                if let Some(main_win) = &mut windows.main
                    && window_id == main_win.id()
                {
                    let reassert = matches!(
                        event,
                        tao::event::WindowEvent::CloseRequested
                            | tao::event::WindowEvent::Focused(_)
                    );
                    main_win.handle_window_event(
                        &event,
                        &mut web_context,
                        &host,
                        &proxy,
                        &rt_handle,
                        control_flow,
                    );
                    if reassert {
                        windows.miniplayer.reassert_topmost();
                    }
                } else if windows.miniplayer.owns(window_id) {
                    windows
                        .miniplayer
                        .handle_window_event(&proxy, &host, &event);
                } else if windows.tray_menu.owns(window_id) {
                    windows.tray_menu.handle_window_event(&host, &event);
                } else if windows.pay_page.owns(window_id) {
                    windows.pay_page.handle_window_event(&event, &host);
                } else if windows.mobile_sync.owns(window_id) {
                    windows.mobile_sync.on_window_event(window_id, &event);
                }
            }
            Event::UserEvent(user) => match user {
                UserEvent::MainThread(job) => job(),
                UserEvent::DialogParent(op) => {
                    op(windows.main.as_ref().and_then(MainWindowHost::raw_parent));
                }
                UserEvent::WindowCmd(cmd) => {
                    if let Some(main_win) = &mut windows.main {
                        main_win.handle_cmd(cmd, &host, &proxy, &rt_handle, control_flow);
                        windows.miniplayer.reassert_topmost();
                    }
                }
                UserEvent::Minimize(ev) => {
                    if let Some(main_win) = &mut windows.main {
                        main_win.handle_minimize_event(
                            ev,
                            &mut web_context,
                            &host,
                            &proxy,
                            &rt_handle,
                        );
                        windows.miniplayer.reassert_topmost();
                    }
                }
                UserEvent::ShowMain => {
                    if let Some(main_win) = &mut windows.main {
                        main_win.show(&mut web_context, &host, &proxy, &rt_handle);
                        windows.miniplayer.reassert_topmost();
                    }
                }
                UserEvent::HideMain => {
                    if let Some(main_win) = &mut windows.main {
                        main_win.hide_to_tray(&host);
                        windows.miniplayer.reassert_topmost();
                    }
                }
                UserEvent::SetTitle(title) => {
                    if let Some(main_win) = &windows.main {
                        main_win.set_title(&title);
                    }
                }
                UserEvent::SetBackground(bg) => {
                    if let Some(main_win) = &mut windows.main {
                        main_win.apply_background(&bg);
                    }
                }
                UserEvent::ApplyZoom => {
                    if let Some(main_win) = &windows.main {
                        main_win.apply_zoom(&host);
                    }
                }
                UserEvent::SyncKeepWebview => {
                    if let Some(main_win) = &mut windows.main {
                        main_win.on_keep_webview_changed(&proxy, &rt_handle);
                    }
                }
                UserEvent::MainPageLoaded => {
                    if let Some(main_win) = &mut windows.main {
                        main_win.on_page_loaded();
                    }
                }
                UserEvent::MainFirstPaint => {
                    if let Some(main_win) = &mut windows.main {
                        main_win.on_first_paint(&host);
                    }
                }
                UserEvent::LoadWatchdog(seq) => {
                    if let Some(main_win) = &mut windows.main {
                        main_win.on_load_watchdog(seq, &host, &proxy, &rt_handle);
                    }
                }
                UserEvent::LoadDiagnosisReady(seq, diagnosis) => {
                    if let Some(main_win) = &mut windows.main {
                        main_win.on_load_diagnosis(seq, diagnosis, &host);
                    }
                }
                #[cfg(target_os = "linux")]
                UserEvent::MainLoadFailed(detail) => {
                    if let Some(main_win) = &mut windows.main {
                        main_win.on_linux_load_failed(detail, &host, &proxy, &rt_handle);
                    }
                }
                #[cfg(target_os = "linux")]
                UserEvent::MainProcessTerminated(detail) => {
                    if let Some(main_win) = &mut windows.main {
                        main_win.on_linux_process_terminated(detail, &host, &proxy, &rt_handle);
                    }
                }
                #[cfg(not(windows))]
                UserEvent::LoadErrorInput(input) => {
                    if let Some(main_win) = &mut windows.main {
                        main_win.on_load_error_input(
                            input,
                            &mut web_context,
                            &host,
                            &proxy,
                            &rt_handle,
                            control_flow,
                        );
                    }
                }
                UserEvent::BlurSettle(seq) => {
                    if let Some(main_win) = &windows.main {
                        main_win.on_blur_settle(seq, &host);
                    }
                }
                UserEvent::ToggleMiniPlayer { anchor } => {
                    windows
                        .miniplayer
                        .toggle_with_anchor(target, &proxy, &host, &rt_handle, anchor);
                }
                UserEvent::ToggleMenu { anchor } => {
                    windows.miniplayer.remember_anchor(anchor);
                    windows
                        .tray_menu
                        .toggle(target, &proxy, &host, &rt_handle, anchor);
                }
                UserEvent::HideMenu => windows.tray_menu.hide(&host),
                #[cfg(any(target_os = "macos", target_os = "windows"))]
                UserEvent::TrayMenu(ev) => {
                    let closed = matches!(ev, crate::events::TrayMenuEvent::Visibility(false));
                    windows
                        .tray_menu
                        .handle_event(ev, &proxy, &host, &rt_handle);
                    if closed {
                        windows.miniplayer.reassert_topmost();
                    }
                }
                UserEvent::MiniPlayer(ev) => {
                    windows
                        .miniplayer
                        .handle_event(ev, target, &proxy, &host, &rt_handle);
                }
                UserEvent::OpenPayPage(req) => {
                    windows.pay_page.open(target, &host, req, &rt_handle)
                }
                UserEvent::ClosePayPage(id) => windows.pay_page.close(id, &host),
                UserEvent::MobileSync(cmd) => windows.mobile_sync.handle(target, cmd),
                #[cfg(target_os = "linux")]
                UserEvent::SetIcon(icon) => {
                    windows.pay_page.set_icon(icon.clone());
                    if let Some(main_win) = &windows.main {
                        main_win.set_icon(icon);
                    }
                }
                UserEvent::Quit => *control_flow = ControlFlow::Exit,
            },
            #[cfg(target_os = "macos")]
            Event::Opened { urls } => handle_opened_urls(&host, urls),
            #[cfg(target_os = "macos")]
            Event::Reopen {
                has_visible_windows,
                ..
            } if reopen_should_show(has_visible_windows) => {
                if let Some(main_win) = &mut windows.main {
                    main_win.show(&mut web_context, &host, &proxy, &rt_handle);
                    windows.miniplayer.reassert_topmost();
                }
            }
            Event::RedrawRequested(window_id) if windows.miniplayer.owns(window_id) => {
                windows.miniplayer.handle_redraw();
            }
            Event::LoopDestroyed => windows.shutdown(&host),
            _ => {}
        }

        if *control_flow == ControlFlow::Exit {
            windows.shutdown(&host);
        }
    });
}

#[cfg(target_os = "linux")]
fn linux_app_id() -> String {
    let flatpak_id = std::env::var("FLATPAK_ID").ok();
    resolve_linux_app_id(flatpak_id.as_deref())
}

#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn resolve_linux_app_id(flatpak_id: Option<&str>) -> String {
    flatpak_id
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .unwrap_or(Setup::app_identifier())
        .to_owned()
}

#[cfg(target_os = "macos")]
fn handle_opened_urls(host: &Host, urls: Vec<url::Url>) {
    let raw: Vec<String> = urls.into_iter().map(String::from).collect();
    host.open_urls(&raw);
}

#[cfg(target_os = "macos")]
fn reopen_should_show(has_visible_windows: bool) -> bool {
    !has_visible_windows
}

#[cfg(windows)]
fn set_windows_app_user_model_id(app_id: &str) {
    use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    use windows::core::HSTRING;

    let id = HSTRING::from(app_id);
    if let Err(error) = unsafe { SetCurrentProcessExplicitAppUserModelID(&id) } {
        tracing::warn!(%error, app_id, "failed to set Windows AppUserModelID");
    }
}

#[cfg(all(test, target_os = "macos"))]
#[path = "macos_events_tests.rs"]
mod macos_events_tests;

#[cfg(test)]
mod linux_app_id_tests {
    use super::resolve_linux_app_id;

    #[test]
    fn flatpak_id_overrides_default_gtk_app_id() {
        assert_eq!(
            resolve_linux_app_id(Some("io.github.zxcloli666.SoundcloudDesktop")),
            "io.github.zxcloli666.SoundcloudDesktop"
        );
        assert_eq!(
            resolve_linux_app_id(Some("  io.github.zxcloli666.SoundcloudDesktop  ")),
            "io.github.zxcloli666.SoundcloudDesktop"
        );
    }

    #[test]
    fn empty_or_missing_flatpak_id_uses_default_app_identifier() {
        assert_eq!(resolve_linux_app_id(None), "com.soundcloud.desktop");
        assert_eq!(resolve_linux_app_id(Some("")), "com.soundcloud.desktop");
        assert_eq!(resolve_linux_app_id(Some("   ")), "com.soundcloud.desktop");
    }
}
