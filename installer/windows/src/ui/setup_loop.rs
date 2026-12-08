use std::path::PathBuf;
use std::time::Duration;

use sc_i18n::Lang;
use scd_native_ui::dialog::setup_dialog_palette;
use scd_paint::{Palette, Renderer, Scene};
use scd_surface::{SurfaceEvent, SurfaceWindow};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::run_return::EventLoopExtRunReturn;

use crate::cli::{CliOptions, UiMode};
use crate::i18n::t;
use crate::icons::register_setup_assets;
use crate::install::{InstallConfig, InstallProgressEvent};
use crate::ui::setup_scene::{build_passive_scene, build_setup_scene};
use crate::ui::setup_state::{
    apply_install_event, handle_setup_action, initial_progress_screen, spawn_install_worker,
};
use crate::ui::window::{WindowMsg, create_surface};
use crate::ui::{
    PASSIVE_HEIGHT, PASSIVE_WIDTH, SetupModel, SetupScreen, UiController, WIN_HEIGHT, WIN_WIDTH,
};
use crate::{INSTALLER_ARCH, sys};

pub(crate) fn run_setup_loop(
    cli: CliOptions,
    lang: Lang,
    embedded_archive: &'static [u8],
    embedded_raw_bytes: u64,
) -> i32 {
    let passive = cli.ui_mode == UiMode::Passive;
    let (w, h) = if passive {
        (PASSIVE_WIDTH as f64, PASSIVE_HEIGHT as f64)
    } else {
        (WIN_WIDTH as f64, WIN_HEIGHT as f64)
    };
    let mut event_loop = EventLoopBuilder::<WindowMsg>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let mut surface = match create_surface(&event_loop, &proxy, w, h, &t(lang, "welcome_title")) {
        Ok(s) => s,
        Err(err) => {
            crate::log_line(format!("[ui] window create failed: {err}"));
            return 1;
        }
    };

    let mut renderer = Renderer::new();
    register_setup_assets(renderer.cache());
    let palette = setup_dialog_palette();
    let mut controller = UiController::default();

    let mut cfg = InstallConfig::from_cli(&cli, embedded_archive, embedded_raw_bytes);
    let initial_screen = if passive {
        initial_progress_screen(lang, &cfg)
    } else {
        SetupScreen::Welcome {
            install_dir: cfg.install_dir.to_string_lossy().into_owned(),
            desktop_shortcut: cfg.create_desktop_shortcut,
            start_with_windows: cfg.start_with_windows,
            required_bytes: cfg.payload.estimated_bytes(),
        }
    };
    let mut model = SetupModel {
        lang,
        version: cfg.version.clone(),
        arch: INSTALLER_ARCH.to_owned(),
        screen: initial_screen,
    };

    let mut scene = paint_setup(
        &mut surface,
        &mut renderer,
        &palette,
        &mut controller,
        &model,
        passive,
    );
    let mut exit_code = 0i32;
    let mut launched_exe: Option<PathBuf> = None;

    if passive {
        spawn_install_worker(cfg.clone(), proxy.clone());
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
                        handle_setup_action(
                            act,
                            &surface,
                            &mut model,
                            &mut cfg,
                            &proxy,
                            &launched_exe,
                            control_flow,
                        );
                        scene = paint_setup(
                            &mut surface,
                            &mut renderer,
                            &palette,
                            &mut controller,
                            &model,
                            passive,
                        );
                    } else if changed {
                        scene = paint_setup(
                            &mut surface,
                            &mut renderer,
                            &palette,
                            &mut controller,
                            &model,
                            passive,
                        );
                    }
                }
            }
            Event::UserEvent(msg) => match msg {
                WindowMsg::Surface(SurfaceEvent::A11y(act)) => {
                    let (changed, action) = controller.handle_a11y(&act);
                    if let Some(a) = action {
                        handle_setup_action(
                            a,
                            &surface,
                            &mut model,
                            &mut cfg,
                            &proxy,
                            &launched_exe,
                            control_flow,
                        );
                        scene = paint_setup(
                            &mut surface,
                            &mut renderer,
                            &palette,
                            &mut controller,
                            &model,
                            passive,
                        );
                    } else if changed {
                        scene = paint_setup(
                            &mut surface,
                            &mut renderer,
                            &palette,
                            &mut controller,
                            &model,
                            passive,
                        );
                    }
                }
                WindowMsg::Install(ev) => {
                    if let InstallProgressEvent::Finished(ref outcome) = ev {
                        exit_code = 0;
                        launched_exe = Some(outcome.main_exe.clone());
                        if passive {
                            if cli.should_relaunch_after_install() {
                                let _ = sys::launch_app(&outcome.main_exe, &cli.relaunch_args);
                            }
                            *control_flow = ControlFlow::Exit;
                            return;
                        }
                    }
                    apply_install_event(&mut model, ev);
                    scene = paint_setup(
                        &mut surface,
                        &mut renderer,
                        &palette,
                        &mut controller,
                        &model,
                        passive,
                    );
                }
                WindowMsg::InstallError(err) => {
                    exit_code = 1;
                    if passive {
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                    let (title, subtitle) = if err.webview2_related {
                        (
                            t(lang, "error_webview2_title"),
                            t(lang, "error_webview2_sub"),
                        )
                    } else {
                        (t(lang, "error_title"), t(lang, "error_generic_sub"))
                    };
                    model.screen = SetupScreen::Error {
                        title,
                        subtitle,
                        detail: err.message,
                        show_guide: err.webview2_related,
                    };
                    scene = paint_setup(
                        &mut surface,
                        &mut renderer,
                        &palette,
                        &mut controller,
                        &model,
                        false,
                    );
                }
                _ => {}
            },
            Event::RedrawRequested(_) => {
                scene = paint_setup(
                    &mut surface,
                    &mut renderer,
                    &palette,
                    &mut controller,
                    &model,
                    passive,
                );
            }
            _ => {}
        }
    });
    exit_code
}

fn paint_setup(
    surface: &mut SurfaceWindow,
    renderer: &mut Renderer,
    palette: &Palette,
    controller: &mut UiController,
    model: &SetupModel,
    passive: bool,
) -> Scene {
    let scale = surface.scale_factor() as f32;
    let scene = if passive {
        build_passive_scene(model, scale)
    } else {
        let (sc, groups) = build_setup_scene(
            model,
            scale,
            controller.focused(),
            controller.focus_visible(),
        );
        controller.set_focus_groups(groups);
        sc
    };
    if let Ok(report) = renderer.render(&scene, palette, Duration::ZERO, controller.interaction())
        && report.changed
    {
        let _ = surface.present_renderer(renderer, report.damage);
        let a11y = scene.accessibility_list(Duration::ZERO, controller.interaction());
        surface.update_accessibility_with_focus(&a11y, controller.focused());
    }
    scene
}
