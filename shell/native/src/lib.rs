pub mod config;
mod events;
mod flyout;
mod follow;
pub mod icons;
mod main_events;
mod main_minimize;
mod main_restore;
mod main_window;
#[cfg(target_os = "macos")]
mod menu;
pub mod minimize;
mod paint_timer;
mod pay_page;
mod pay_visit;
mod popover;
mod snapshot;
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
use crate::pay_page::{PayPage, PayPageState};
use crate::popover::PopoverState;
use crate::tray_menu::TrayMenuState;
use crate::window_port::MainWindowPort;

#[derive(Default)]
pub struct RunOptions {
    pub dev_ui: Option<String>,
    pub print_url: bool,
}

pub fn run(mut setup: Setup, options: RunOptions) -> Result<(), String> {
    let data_dir = setup.data_dir.clone();
    let local_data_dir = setup.local_data_dir.clone();
    let cache_dir = setup.cache_dir.clone();

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("tokio runtime failed: {error}"))?;

    let mut loop_builder = EventLoopBuilder::<UserEvent>::with_user_event();
    #[cfg(target_os = "linux")]
    loop_builder.with_app_id(Setup::app_identifier());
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

    let host = Arc::new(
        runtime
            .block_on(Host::start(setup, window_port, options.dev_ui.as_deref()))
            .map_err(|error| error.to_string())?,
    );

    let mut web_context = webview::web_context_for_dirs(&cache_dir, &local_data_dir);
    let mut main: Option<MainWindowHost> = None;
    let mut popover = PopoverState::default();
    let mut tray_menu = TrayMenuState::default();
    let mut pay_page = PayPageState::default();
    let mut shut_down = false;
    let rt_handle = runtime.handle().clone();
    let print_url = options.print_url;

    event_loop.run(move |event, target, control_flow| {
        *control_flow = ControlFlow::Wait;
        #[cfg(target_os = "macos")]
        let _keep_menu = &_menu;

        match event {
            Event::NewEvents(StartCause::Init) => {
                if main.is_none() {
                    match MainWindowHost::create(target, &mut web_context, &host, &proxy, &data_dir)
                    {
                        Ok(window) => {
                            main = Some(window);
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
                if let Some(main_win) = &mut main
                    && window_id == main_win.id()
                {
                    main_win.handle_window_event(
                        &event,
                        &mut web_context,
                        &host,
                        &proxy,
                        &rt_handle,
                        control_flow,
                    );
                } else if popover.owns(window_id) {
                    popover.handle_window_event(&host, &event);
                } else if tray_menu.owns(window_id) {
                    tray_menu.handle_window_event(&host, &event);
                } else if pay_page.owns(window_id) {
                    pay_page.handle_window_event(&event);
                }
            }
            Event::UserEvent(user) => match user {
                UserEvent::MainThread(job) => job(),
                UserEvent::DialogParent(op) => {
                    op(main.as_ref().and_then(MainWindowHost::raw_parent));
                }
                UserEvent::WindowCmd(cmd) => {
                    if let Some(main_win) = &mut main {
                        main_win.handle_cmd(cmd, &host, &proxy, &rt_handle, control_flow);
                    }
                }
                UserEvent::Minimize(ev) => {
                    if let Some(main_win) = &mut main {
                        main_win.handle_minimize_event(
                            ev,
                            &mut web_context,
                            &host,
                            &proxy,
                            &rt_handle,
                        );
                    }
                }
                UserEvent::ShowMain => {
                    if let Some(main_win) = &mut main {
                        main_win.show(&mut web_context, &host, &proxy, &rt_handle);
                    }
                }
                UserEvent::HideMain => {
                    if let Some(main_win) = &mut main {
                        main_win.hide_to_tray(&host);
                    }
                }
                UserEvent::SetTitle(title) => {
                    if let Some(main_win) = &main {
                        main_win.set_title(&title);
                    }
                }
                UserEvent::SetBackground(bg) => {
                    if let Some(main_win) = &mut main {
                        main_win.apply_background(&bg);
                    }
                }
                UserEvent::ApplyZoom => {
                    if let Some(main_win) = &main {
                        main_win.apply_zoom(&host);
                    }
                }
                UserEvent::MainPageLoaded => {
                    if let Some(main_win) = &main {
                        main_win.on_page_loaded();
                    }
                }
                UserEvent::MainFirstPaint => {
                    if let Some(main_win) = &mut main {
                        main_win.on_first_paint(&host);
                    }
                }
                UserEvent::BlurSettle(seq) => {
                    if let Some(main_win) = &main {
                        main_win.on_blur_settle(seq, &host);
                    }
                }
                UserEvent::TogglePopover { anchor, trigger } => {
                    if let Some(main_win) = &main {
                        popover.toggle(
                            target,
                            &mut web_context,
                            &host,
                            &main_win.window,
                            anchor,
                            trigger,
                        );
                    }
                }
                UserEvent::HidePopover => popover.hide(&host),
                UserEvent::StartPopoverDrag => popover.start_drag(),
                UserEvent::PopoverDpr(dpr) => popover.report_dpr(dpr),
                UserEvent::ToggleMenu { anchor } => {
                    tray_menu.toggle(target, &proxy, &host, &rt_handle, anchor);
                }
                UserEvent::HideMenu => tray_menu.hide(&host),
                #[cfg(any(target_os = "macos", target_os = "windows"))]
                UserEvent::TrayMenu(ev) => tray_menu.handle_event(ev, &proxy, &host, &rt_handle),
                UserEvent::OpenPayPage(req) => pay_page.open(target, req, &rt_handle),
                UserEvent::ClosePayPage(id) => pay_page.close(id),
                #[cfg(target_os = "linux")]
                UserEvent::SetIcon(icon) => {
                    if let Some(main_win) = &main {
                        main_win.set_icon(icon);
                    }
                }
                UserEvent::Quit => *control_flow = ControlFlow::Exit,
            },
            #[cfg(target_os = "macos")]
            Event::Opened { urls } => {
                let raw: Vec<String> = urls.into_iter().map(String::from).collect();
                host.open_urls(&raw);
            }
            #[cfg(target_os = "macos")]
            Event::Reopen {
                has_visible_windows: false,
                ..
            } => {
                if let Some(main_win) = &mut main {
                    main_win.show(&mut web_context, &host, &proxy, &rt_handle);
                }
            }
            Event::LoopDestroyed => shutdown_all(
                &mut shut_down,
                &mut main,
                &mut popover,
                &mut tray_menu,
                &mut pay_page,
                &host,
            ),
            _ => {}
        }

        if *control_flow == ControlFlow::Exit {
            shutdown_all(
                &mut shut_down,
                &mut main,
                &mut popover,
                &mut tray_menu,
                &mut pay_page,
                &host,
            );
        }
    });
}

fn shutdown_all(
    shut_down: &mut bool,
    main: &mut Option<MainWindowHost>,
    popover: &mut PopoverState,
    tray_menu: &mut TrayMenuState,
    pay_page: &mut PayPageState,
    host: &Host,
) {
    if *shut_down {
        return;
    }
    *shut_down = true;
    if let Some(main_win) = main.as_mut() {
        main_win.save_bounds();
    }
    let hidden = visibility::pages_hidden(host);
    pay_page.close(None);
    popover.close();
    tray_menu.close();
    if let Some(main_win) = main.as_mut() {
        main_win.drop_webview();
    }
    host.shutdown_for_exit(hidden);
}
