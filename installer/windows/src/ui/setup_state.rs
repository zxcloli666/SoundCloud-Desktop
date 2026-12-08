use std::path::PathBuf;
use std::thread;

use sc_i18n::Lang;
use scd_surface::SurfaceWindow;
use tao::event_loop::{ControlFlow, EventLoopProxy};

use crate::i18n::t;
use crate::install::{InstallConfig, InstallProgressEvent, run_install};
use crate::sys;
use crate::ui::window::WindowMsg;
use crate::ui::{SetupModel, SetupScreen, TaskRow, TaskStatus, UiAction};
use crate::webview2::{WebView2Event, guide_url};

pub(crate) fn initial_progress_screen(lang: Lang, cfg: &InstallConfig) -> SetupScreen {
    let tasks = vec![
        TaskRow {
            label: t(lang, "task_extract"),
            detail: t(lang, "status_queued"),
            status: TaskStatus::Active,
        },
        TaskRow {
            label: t(lang, "task_webview2"),
            detail: t(lang, "status_queued"),
            status: TaskStatus::Queued,
        },
        TaskRow {
            label: t(lang, "task_shortcuts"),
            detail: t(lang, "status_queued"),
            status: TaskStatus::Queued,
        },
    ];
    SetupScreen::Progress {
        stage_label: t(lang, "stage_closing"),
        percent: 5,
        current_file: String::new(),
        done_bytes: 0,
        total_bytes: cfg.payload.estimated_bytes(),
        install_dir: cfg.install_dir.to_string_lossy().into_owned(),
        tasks,
        is_update: cfg.update_mode,
    }
}

pub(crate) fn apply_install_event(model: &mut SetupModel, event: InstallProgressEvent) {
    let lang = model.lang;
    match event {
        InstallProgressEvent::ClosingApp => {
            if let SetupScreen::Progress {
                stage_label,
                percent,
                ..
            } = &mut model.screen
            {
                *stage_label = t(lang, "stage_closing");
                *percent = 6;
            }
        }
        InstallProgressEvent::Extracting(prog) => {
            if let SetupScreen::Progress {
                stage_label,
                percent,
                current_file,
                done_bytes,
                total_bytes,
                tasks,
                ..
            } = &mut model.screen
            {
                *stage_label = t(lang, "stage_extracting");
                *current_file = prog.file;
                *done_bytes = prog.done_bytes;
                *total_bytes = prog.total_bytes;
                let frac = if prog.total_bytes > 0 {
                    (prog.done_bytes as f64 / prog.total_bytes as f64).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                *percent = 10 + (frac * 45.0).round() as u8;
                if let Some(first) = tasks.first_mut() {
                    first.status = TaskStatus::Active;
                    first.detail = format!("{}%", (frac * 100.0).round() as u8);
                }
            }
        }
        InstallProgressEvent::ExtractDone { bytes } => {
            if let SetupScreen::Progress {
                percent,
                done_bytes,
                total_bytes,
                tasks,
                ..
            } = &mut model.screen
            {
                *percent = 58;
                *done_bytes = bytes;
                *total_bytes = (*total_bytes).max(bytes);
                if let Some(first) = tasks.first_mut() {
                    first.status = TaskStatus::Done;
                    first.detail = t(lang, "status_done");
                }
            }
        }
        InstallProgressEvent::CheckingWebView2 => {
            if let SetupScreen::Progress {
                stage_label,
                percent,
                tasks,
                ..
            } = &mut model.screen
            {
                *stage_label = t(lang, "stage_webview2_check");
                *percent = 62;
                if let Some(second) = tasks.get_mut(1) {
                    second.status = TaskStatus::Active;
                    second.detail = String::new();
                }
            }
        }
        InstallProgressEvent::WebView2(ev) => {
            if let SetupScreen::Progress {
                stage_label,
                percent,
                tasks,
                ..
            } = &mut model.screen
            {
                match ev {
                    WebView2Event::Downloading { done, total, .. } => {
                        *stage_label = t(lang, "stage_webview2_download");
                        let frac = total
                            .filter(|&n| n > 0)
                            .map(|n| (done as f64 / n as f64).clamp(0.0, 1.0))
                            .unwrap_or(0.3);
                        *percent = 64 + (frac * 16.0).round() as u8;
                        if let Some(second) = tasks.get_mut(1) {
                            second.detail = format!("{}%", (frac * 100.0).round() as u8);
                        }
                    }
                    WebView2Event::VerifyingSignature => {
                        *stage_label = t(lang, "stage_webview2_verify");
                        *percent = 82;
                    }
                    WebView2Event::Installing => {
                        *stage_label = t(lang, "stage_webview2_install");
                        *percent = 86;
                    }
                }
            }
        }
        InstallProgressEvent::WebView2Done { detail } => {
            if let SetupScreen::Progress { percent, tasks, .. } = &mut model.screen {
                *percent = 90;
                if let Some(second) = tasks.get_mut(1) {
                    second.status = TaskStatus::Done;
                    second.detail = if detail.is_empty() {
                        t(lang, "status_skipped")
                    } else {
                        detail
                    };
                }
            }
        }
        InstallProgressEvent::Shortcuts => {
            if let SetupScreen::Progress {
                stage_label,
                percent,
                tasks,
                ..
            } = &mut model.screen
            {
                *stage_label = t(lang, "stage_shortcuts");
                *percent = 95;
                if let Some(third) = tasks.get_mut(2) {
                    third.status = TaskStatus::Active;
                }
            }
        }
        InstallProgressEvent::Finished(outcome) => {
            model.screen = SetupScreen::Done {
                install_dir: outcome.install_dir.to_string_lossy().into_owned(),
                desktop_shortcut: outcome.desktop_shortcut,
                start_with_windows: outcome.autostart,
                elapsed_secs: outcome.elapsed.as_secs_f32(),
            };
        }
    }
}

pub(crate) fn handle_setup_action(
    action: UiAction,
    surface: &SurfaceWindow,
    model: &mut SetupModel,
    cfg: &mut InstallConfig,
    proxy: &EventLoopProxy<WindowMsg>,
    launched_exe: &Option<PathBuf>,
    control_flow: &mut ControlFlow,
) {
    match action {
        UiAction::Minimize => surface.window().set_minimized(true),
        UiAction::Close => *control_flow = ControlFlow::Exit,
        UiAction::DragWindow => {
            let _ = surface.window().drag_window();
        }
        UiAction::BrowseFolder => {
            if let Some(dir) = sys::pick_folder(&cfg.install_dir) {
                cfg.install_dir = dir.clone();
                if let SetupScreen::Welcome { install_dir, .. } = &mut model.screen {
                    *install_dir = dir.to_string_lossy().into_owned();
                }
            }
        }
        UiAction::ToggleDesktopShortcut => {
            cfg.create_desktop_shortcut = !cfg.create_desktop_shortcut;
            if let SetupScreen::Welcome {
                desktop_shortcut, ..
            } = &mut model.screen
            {
                *desktop_shortcut = cfg.create_desktop_shortcut;
            }
        }
        UiAction::ToggleStartWithWindows => {
            cfg.start_with_windows = !cfg.start_with_windows;
            if let SetupScreen::Welcome {
                start_with_windows, ..
            } = &mut model.screen
            {
                *start_with_windows = cfg.start_with_windows;
            }
        }
        UiAction::StartInstall | UiAction::RetryInstall => {
            model.screen = initial_progress_screen(model.lang, cfg);
            spawn_install_worker(cfg.clone(), proxy.clone());
        }
        UiAction::LaunchApp => {
            if let Some(exe) = launched_exe {
                let _ = sys::launch_app(exe, &[]);
            }
            *control_flow = ControlFlow::Exit;
        }
        UiAction::OpenGuide => {
            let _ = sys::open_url(guide_url(model.lang));
        }
        UiAction::ToggleKeepData | UiAction::StartUninstall => {}
    }
}

pub(crate) fn spawn_install_worker(cfg: InstallConfig, proxy: EventLoopProxy<WindowMsg>) {
    thread::spawn(move || {
        let p_ev = proxy.clone();
        let res = run_install(&cfg, move |ev| {
            let _ = p_ev.send_event(WindowMsg::Install(ev));
        });
        if let Err(err) = res {
            let _ = proxy.send_event(WindowMsg::InstallError(err));
        }
    });
}
