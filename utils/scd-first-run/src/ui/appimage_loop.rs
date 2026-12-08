use std::path::Path;
use std::time::Duration;

use sc_i18n::Lang;
use scd_native_ui::dialog::modal_dialog_palette;
use scd_paint::{Palette, Renderer, Scene};
use scd_surface::{SurfaceEvent, SurfaceWindow, WindowMaterial};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::run_return::EventLoopExtRunReturn;

use crate::appimage::install_appimage_integration;
use crate::i18n::t;
use crate::icons::register_first_run_assets;
use crate::prefs::{load_prefs, save_prefs};
use crate::ui::appimage_scene::build_appimage_scene;
use crate::ui::window::create_dialog_surface;
use crate::ui::{
    APPIMAGE_DLG_HEIGHT, APPIMAGE_DLG_WIDTH, APPIMAGE_RADIUS, AppImageDialogModel,
    AppImageDialogScreen, DialogAction, DialogController,
};

#[derive(Debug)]
enum LoopMsg {
    Surface(SurfaceEvent),
}

pub fn run_appimage_dialog(
    appimage_path: &Path,
    xdg_data_home: &Path,
    data_dir: &Path,
    display_desktop_path: String,
    lang: Lang,
) {
    let mut event_loop = EventLoopBuilder::<LoopMsg>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let mut surface = match create_dialog_surface(
        &event_loop,
        move |ev| proxy.send_event(LoopMsg::Surface(ev)).is_ok(),
        t(lang, "appimage_window_title"),
        f64::from(APPIMAGE_DLG_WIDTH),
        f64::from(APPIMAGE_DLG_HEIGHT),
        f64::from(APPIMAGE_RADIUS),
        WindowMaterial::None,
    ) {
        Ok(s) => s,
        Err(err) => {
            tracing::warn!(%err, "failed to open AppImage integration dialog");
            return;
        }
    };

    let mut renderer = Renderer::new();
    register_first_run_assets(renderer.cache());
    let palette = modal_dialog_palette();
    let mut controller = DialogController::default();
    let mut model = AppImageDialogModel {
        lang,
        display_desktop_path,
        screen: AppImageDialogScreen::Prompt,
    };
    let mut scene = paint(
        &mut surface,
        &mut renderer,
        &palette,
        &mut controller,
        &model,
    );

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
                        handle_action(
                            act,
                            &surface,
                            &mut model,
                            appimage_path,
                            xdg_data_home,
                            data_dir,
                            control_flow,
                        );
                        scene = paint(
                            &mut surface,
                            &mut renderer,
                            &palette,
                            &mut controller,
                            &model,
                        );
                    } else if changed {
                        scene = paint(
                            &mut surface,
                            &mut renderer,
                            &palette,
                            &mut controller,
                            &model,
                        );
                    }
                }
            }
            Event::UserEvent(LoopMsg::Surface(SurfaceEvent::A11y(act))) => {
                let (changed, action) = controller.handle_a11y(&act);
                if let Some(a) = action {
                    handle_action(
                        a,
                        &surface,
                        &mut model,
                        appimage_path,
                        xdg_data_home,
                        data_dir,
                        control_flow,
                    );
                    scene = paint(
                        &mut surface,
                        &mut renderer,
                        &palette,
                        &mut controller,
                        &model,
                    );
                } else if changed {
                    scene = paint(
                        &mut surface,
                        &mut renderer,
                        &palette,
                        &mut controller,
                        &model,
                    );
                }
            }
            Event::RedrawRequested(_) => {
                scene = paint(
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
}

fn handle_action(
    action: DialogAction,
    surface: &SurfaceWindow,
    model: &mut AppImageDialogModel,
    appimage_path: &Path,
    xdg_data_home: &Path,
    data_dir: &Path,
    control_flow: &mut ControlFlow,
) {
    match action {
        DialogAction::DragWindow => {
            let _ = surface.window().drag_window();
        }
        DialogAction::NotNow => *control_flow = ControlFlow::Exit,
        DialogAction::DontAskAndClose => {
            let mut prefs = load_prefs(data_dir);
            prefs.skip_appimage_integration = true;
            if let Err(err) = save_prefs(data_dir, &prefs) {
                tracing::warn!(%err, "failed to persist skip_appimage_integration");
            }
            *control_flow = ControlFlow::Exit;
        }
        DialogAction::AddAppImage => {
            match install_appimage_integration(appimage_path, xdg_data_home) {
                Ok(_) => *control_flow = ControlFlow::Exit,
                Err(err) => {
                    model.screen = AppImageDialogScreen::Error {
                        detail: err.to_string(),
                    };
                }
            }
        }
        _ => {}
    }
}

fn paint(
    surface: &mut SurfaceWindow,
    renderer: &mut Renderer,
    palette: &Palette,
    controller: &mut DialogController,
    model: &AppImageDialogModel,
) -> Scene {
    let scale = surface.scale_factor() as f32;
    let (scene, groups) = build_appimage_scene(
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
