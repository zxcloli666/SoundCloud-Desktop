use std::thread;
use std::time::Duration;

use sc_i18n::Lang;
use scd_native_ui::dialog::modal_dialog_palette;
use scd_paint::{Palette, Renderer, Scene};
use scd_surface::{SurfaceEvent, SurfaceWindow, WindowMaterial};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::run_return::EventLoopExtRunReturn;

use crate::FirstRunOutcome;
use crate::i18n::t;
use crate::icons::register_first_run_assets;
use crate::mac_detect::MoveContext;
use crate::mac_ops::{MoveConfig, MoveError, MoveStage, execute_move};
use crate::prefs::{load_prefs, save_prefs};
use crate::ui::mac_scene::build_mac_move_scene;
use crate::ui::window::create_dialog_surface;
use crate::ui::{
    DLG_RADIUS, DialogAction, DialogController, MAC_DLG_HEIGHT, MAC_DLG_WIDTH, MoveDialogModel,
    MoveDialogScreen,
};

#[derive(Debug)]
enum LoopMsg {
    Surface(SurfaceEvent),
    Stage(MoveStage),
    Done,
    Error(MoveError),
}

pub fn run_mac_move_dialog(ctx: MoveContext, config: MoveConfig, lang: Lang) -> FirstRunOutcome {
    let mut event_loop = EventLoopBuilder::<LoopMsg>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let sink_proxy = proxy.clone();
    let mut surface = match create_dialog_surface(
        &event_loop,
        move |ev| sink_proxy.send_event(LoopMsg::Surface(ev)).is_ok(),
        t(lang, "mac_move_window_title"),
        f64::from(MAC_DLG_WIDTH),
        f64::from(MAC_DLG_HEIGHT),
        f64::from(DLG_RADIUS),
        WindowMaterial::Vibrancy,
    ) {
        Ok(s) => s,
        Err(err) => {
            tracing::warn!(%err, "failed to open Move to Applications dialog");
            return FirstRunOutcome::Continue;
        }
    };

    let mut renderer = Renderer::new();
    register_first_run_assets(renderer.cache());
    let palette = modal_dialog_palette();
    let mut controller = DialogController::default();

    let mut dont_ask = false;
    let mut model = MoveDialogModel {
        lang,
        screen: MoveDialogScreen::Prompt {
            origin_label: ctx.origin.pill_label(lang),
            needs_admin: ctx.needs_admin,
            dont_ask_again: dont_ask,
        },
    };
    let mut scene = paint(
        &mut surface,
        &mut renderer,
        &palette,
        &mut controller,
        &model,
    );
    let mut outcome = FirstRunOutcome::Continue;
    let mut busy = false;

    event_loop.run_return(|event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event, .. } => {
                if matches!(event, WindowEvent::CloseRequested) {
                    if !busy {
                        persist_skip_if_checked(&config.data_dir, dont_ask);
                        *control_flow = ControlFlow::Exit;
                    }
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
                            &mut dont_ask,
                            &mut busy,
                            &ctx,
                            &config,
                            &proxy,
                            control_flow,
                        );
                    }
                    if action.is_some() || changed {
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
            Event::UserEvent(msg) => match msg {
                LoopMsg::Surface(SurfaceEvent::A11y(act)) => {
                    let (changed, action) = controller.handle_a11y(&act);
                    if let Some(a) = action {
                        handle_action(
                            a,
                            &surface,
                            &mut model,
                            &mut dont_ask,
                            &mut busy,
                            &ctx,
                            &config,
                            &proxy,
                            control_flow,
                        );
                    }
                    if action.is_some() || changed {
                        scene = paint(
                            &mut surface,
                            &mut renderer,
                            &palette,
                            &mut controller,
                            &model,
                        );
                    }
                }
                LoopMsg::Surface(_) => {}
                LoopMsg::Stage(stage) => {
                    let (key, pct) = match stage {
                        MoveStage::QuittingPrevious => ("mac_stage_quitting", 20),
                        MoveStage::Copying => ("mac_stage_copying", 52),
                        MoveStage::RequestingAdmin => ("mac_stage_admin", 68),
                        MoveStage::Relaunching => ("mac_stage_relaunching", 92),
                    };
                    model.screen = MoveDialogScreen::Moving {
                        stage_label: t(lang, key),
                        percent: pct,
                    };
                    scene = paint(
                        &mut surface,
                        &mut renderer,
                        &palette,
                        &mut controller,
                        &model,
                    );
                }
                LoopMsg::Done => {
                    outcome = FirstRunOutcome::ExitForRelaunch;
                    *control_flow = ControlFlow::Exit;
                }
                LoopMsg::Error(err) => {
                    busy = false;
                    let detail = match err {
                        MoveError::AdminCancelled => t(lang, "mac_error_admin_cancelled"),
                        MoveError::Failed(msg) => {
                            format!("{} ({msg})", t(lang, "mac_error_generic"))
                        }
                    };
                    model.screen = MoveDialogScreen::Error {
                        detail,
                        dont_ask_again: dont_ask,
                    };
                    scene = paint(
                        &mut surface,
                        &mut renderer,
                        &palette,
                        &mut controller,
                        &model,
                    );
                }
            },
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

    outcome
}

#[allow(clippy::too_many_arguments)]
fn handle_action(
    action: DialogAction,
    surface: &SurfaceWindow,
    model: &mut MoveDialogModel,
    dont_ask: &mut bool,
    busy: &mut bool,
    ctx: &MoveContext,
    config: &MoveConfig,
    proxy: &EventLoopProxy<LoopMsg>,
    control_flow: &mut ControlFlow,
) {
    match action {
        DialogAction::DragWindow => {
            let _ = surface.window().drag_window();
        }
        DialogAction::ToggleDontAsk if !*busy => {
            *dont_ask = !*dont_ask;
            match &mut model.screen {
                MoveDialogScreen::Prompt { dont_ask_again, .. }
                | MoveDialogScreen::Error { dont_ask_again, .. } => {
                    *dont_ask_again = *dont_ask;
                }
                MoveDialogScreen::Moving { .. } => {}
            }
        }
        DialogAction::NotNow if !*busy => {
            persist_skip_if_checked(&config.data_dir, *dont_ask);
            *control_flow = ControlFlow::Exit;
        }
        DialogAction::MoveNow if !*busy => {
            *busy = true;
            model.screen = MoveDialogScreen::Moving {
                stage_label: t(model.lang, "mac_stage_quitting"),
                percent: 15,
            };
            let ctx = ctx.clone();
            let cfg = config.clone();
            let p = proxy.clone();
            thread::spawn(move || {
                let p_stage = p.clone();
                match execute_move(&ctx, &cfg, move |st| {
                    let _ = p_stage.send_event(LoopMsg::Stage(st));
                }) {
                    Ok(_) => {
                        let _ = p.send_event(LoopMsg::Done);
                    }
                    Err(err) => {
                        let _ = p.send_event(LoopMsg::Error(err));
                    }
                }
            });
        }
        _ => {}
    }
}

fn persist_skip_if_checked(data_dir: &std::path::Path, dont_ask: bool) {
    if !dont_ask {
        return;
    }
    let mut prefs = load_prefs(data_dir);
    prefs.skip_move_to_applications = true;
    if let Err(err) = save_prefs(data_dir, &prefs) {
        tracing::warn!(%err, "failed to persist skip_move_to_applications");
    }
}

fn paint(
    surface: &mut SurfaceWindow,
    renderer: &mut Renderer,
    palette: &Palette,
    controller: &mut DialogController,
    model: &MoveDialogModel,
) -> Scene {
    let scale = surface.scale_factor() as f32;
    let (scene, groups) = build_mac_move_scene(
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
