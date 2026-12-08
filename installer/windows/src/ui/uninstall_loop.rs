use std::thread;
use std::time::Duration;

use sc_i18n::Lang;
use scd_native_ui::dialog::setup_dialog_palette;
use scd_paint::{Palette, Renderer, Scene};
use scd_surface::{SurfaceEvent, SurfaceWindow};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::run_return::EventLoopExtRunReturn;

use crate::cli::{CliOptions, UiMode};
use crate::i18n::t;
use crate::icons::register_setup_assets;
use crate::ui::uninstall_scene::build_uninstall_scene;
use crate::ui::window::{WindowMsg, create_surface};
use crate::ui::{UiAction, UiController, UninstallModel, UninstallScreen, WIN_HEIGHT, WIN_WIDTH};
use crate::uninstall::{
    UninstallConfig, UninstallProgressEvent, measure_uninstall_sizes, run_uninstall,
};

pub(crate) fn run_uninstall_loop(cli: CliOptions, lang: Lang, version: &str) -> i32 {
    let passive = cli.ui_mode == UiMode::Passive;
    let mut event_loop = EventLoopBuilder::<WindowMsg>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let mut surface = match create_surface(
        &event_loop,
        &proxy,
        WIN_WIDTH as f64,
        WIN_HEIGHT as f64,
        &t(lang, "uninstall_title"),
    ) {
        Ok(s) => s,
        Err(err) => {
            crate::log_line(format!("[ui] uninstall window failed: {err}"));
            return 1;
        }
    };

    let mut renderer = Renderer::new();
    register_setup_assets(renderer.cache());
    let palette = setup_dialog_palette();
    let mut controller = UiController::default();
    let mut cfg = UninstallConfig::from_cli(&cli);
    let sizes = measure_uninstall_sizes(&cfg.install_dir);

    let mut model = UninstallModel {
        lang,
        version: version.to_owned(),
        screen: if passive {
            UninstallScreen::Progress {
                stage_label: t(lang, "stage_closing"),
                percent: 10,
                install_dir: cfg.install_dir.to_string_lossy().into_owned(),
            }
        } else {
            UninstallScreen::Confirm {
                install_dir: cfg.install_dir.to_string_lossy().into_owned(),
                app_bytes: sizes.app_bytes,
                data_bytes: sizes.data_bytes,
                keep_data: cfg.keep_data,
            }
        },
    };

    let mut scene = paint_uninstall(
        &mut surface,
        &mut renderer,
        &palette,
        &mut controller,
        &model,
    );
    let mut exit_code = 0i32;

    if passive {
        spawn_uninstall_worker(cfg.clone(), proxy.clone());
    }

    event_loop.run_return(|event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event, .. } => {
                if matches!(event, WindowEvent::CloseRequested) {
                    *control_flow = ControlFlow::Exit;
                    return;
                }
                if let Some(inp) = surface.translate_window_event(&event) {
                    if matches!(inp, scd_surface::SurfaceInput::ScaleChanged { .. }) {
                        renderer.invalidate();
                    }
                    let (changed, action) = controller.handle_input(&scene, &inp);
                    if let Some(act) = action {
                        handle_uninstall_action(
                            act,
                            &surface,
                            &mut model,
                            &mut cfg,
                            &proxy,
                            control_flow,
                        );
                        scene = paint_uninstall(
                            &mut surface,
                            &mut renderer,
                            &palette,
                            &mut controller,
                            &model,
                        );
                    } else if changed {
                        scene = paint_uninstall(
                            &mut surface,
                            &mut renderer,
                            &palette,
                            &mut controller,
                            &model,
                        );
                    }
                }
            }
            Event::UserEvent(msg) => match msg {
                WindowMsg::Surface(SurfaceEvent::A11y(act)) => {
                    let (changed, action) = controller.handle_a11y(&act);
                    if let Some(a) = action {
                        handle_uninstall_action(
                            a,
                            &surface,
                            &mut model,
                            &mut cfg,
                            &proxy,
                            control_flow,
                        );
                        scene = paint_uninstall(
                            &mut surface,
                            &mut renderer,
                            &palette,
                            &mut controller,
                            &model,
                        );
                    } else if changed {
                        scene = paint_uninstall(
                            &mut surface,
                            &mut renderer,
                            &palette,
                            &mut controller,
                            &model,
                        );
                    }
                }
                WindowMsg::Uninstall(ev) => {
                    match ev {
                        UninstallProgressEvent::ClosingApp => {
                            set_uninstall_prog(&mut model, &t(lang, "stage_closing"), 18);
                        }
                        UninstallProgressEvent::RemovingFiles => {
                            set_uninstall_prog(&mut model, &t(lang, "removing_title"), 48);
                        }
                        UninstallProgressEvent::CleaningRegistry => {
                            set_uninstall_prog(&mut model, &t(lang, "removing_sub"), 76);
                        }
                        UninstallProgressEvent::RemovingData => {
                            set_uninstall_prog(&mut model, &t(lang, "data_removed"), 90);
                        }
                        UninstallProgressEvent::Finished => {
                            if passive {
                                *control_flow = ControlFlow::Exit;
                                return;
                            }
                            model.screen = UninstallScreen::Done {
                                kept_data: cfg.keep_data,
                            };
                        }
                    }
                    scene = paint_uninstall(
                        &mut surface,
                        &mut renderer,
                        &palette,
                        &mut controller,
                        &model,
                    );
                }
                WindowMsg::UninstallError(detail) => {
                    exit_code = 1;
                    if passive {
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                    model.screen = UninstallScreen::Error { detail };
                    scene = paint_uninstall(
                        &mut surface,
                        &mut renderer,
                        &palette,
                        &mut controller,
                        &model,
                    );
                }
                _ => {}
            },
            Event::RedrawRequested(_) => {
                scene = paint_uninstall(
                    &mut surface,
                    &mut renderer,
                    &palette,
                    &mut controller,
                    &model,
                );
            }
            _ => {}
        }
    });
    exit_code
}

fn paint_uninstall(
    surface: &mut SurfaceWindow,
    renderer: &mut Renderer,
    palette: &Palette,
    controller: &mut UiController,
    model: &UninstallModel,
) -> Scene {
    let scale = surface.scale_factor() as f32;
    let (scene, groups) = build_uninstall_scene(
        model,
        scale,
        controller.focused(),
        controller.focus_visible(),
    );
    controller.set_focus_groups(groups);
    if let Ok(report) = renderer.render(&scene, palette, Duration::ZERO, controller.interaction())
        && report.changed
    {
        let _ = surface.present_renderer(renderer, report.damage);
        let a11y = scene.accessibility_list(Duration::ZERO, controller.interaction());
        surface.update_accessibility_with_focus(&a11y, controller.focused());
    }
    scene
}

fn handle_uninstall_action(
    action: UiAction,
    surface: &SurfaceWindow,
    model: &mut UninstallModel,
    cfg: &mut UninstallConfig,
    proxy: &EventLoopProxy<WindowMsg>,
    control_flow: &mut ControlFlow,
) {
    match action {
        UiAction::Minimize => surface.window().set_minimized(true),
        UiAction::Close => *control_flow = ControlFlow::Exit,
        UiAction::DragWindow => {
            let _ = surface.window().drag_window();
        }
        UiAction::ToggleKeepData => {
            cfg.keep_data = !cfg.keep_data;
            if let UninstallScreen::Confirm { keep_data, .. } = &mut model.screen {
                *keep_data = cfg.keep_data;
            }
        }
        UiAction::StartUninstall => {
            model.screen = UninstallScreen::Progress {
                stage_label: t(model.lang, "stage_closing"),
                percent: 10,
                install_dir: cfg.install_dir.to_string_lossy().into_owned(),
            };
            spawn_uninstall_worker(cfg.clone(), proxy.clone());
        }
        _ => {}
    }
}

fn set_uninstall_prog(model: &mut UninstallModel, label: &str, pct: u8) {
    if let UninstallScreen::Progress {
        stage_label,
        percent,
        ..
    } = &mut model.screen
    {
        *stage_label = label.to_owned();
        *percent = pct;
    }
}

fn spawn_uninstall_worker(cfg: UninstallConfig, proxy: EventLoopProxy<WindowMsg>) {
    thread::spawn(move || {
        let p_ev = proxy.clone();
        let res = run_uninstall(&cfg, move |ev| {
            let _ = p_ev.send_event(WindowMsg::Uninstall(ev));
        });
        if let Err(err) = res {
            let _ = proxy.send_event(WindowMsg::UninstallError(err));
        }
    });
}
