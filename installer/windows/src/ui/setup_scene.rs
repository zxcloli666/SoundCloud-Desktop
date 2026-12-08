use sc_i18n::Lang;
use scd_native_ui::FocusGroup;
use scd_native_ui::dialog::theme::SHELL_SHEEN;
use scd_native_ui::dialog::{push_window_base, push_window_chrome, push_window_rim};
use scd_paint::{LayerId, Rect, Scene};

use crate::i18n::t;
use crate::icons::SetupIcon;
use crate::ui::rail::push_left_rail;
use crate::ui::setup_done::draw_setup_done;
use crate::ui::setup_error::draw_setup_error;
use crate::ui::setup_progress::draw_setup_progress;
use crate::ui::setup_welcome::draw_setup_welcome;
use crate::ui::steps::{StepSpec, StepState};
use crate::ui::{SHELL_RADIUS, SetupModel, SetupScreen, WIN_HEIGHT, WIN_WIDTH};

pub use crate::ui::setup_passive::build_passive_scene;

pub fn build_setup_scene(
    model: &SetupModel,
    scale: f32,
    focused: Option<&LayerId>,
    show_focus: bool,
) -> (Scene, Vec<FocusGroup>) {
    let mut scene = Scene::new(WIN_WIDTH, WIN_HEIGHT, scale);
    let lang = model.lang;
    let steps = setup_steps(lang, &model.screen);

    push_window_base(&mut scene, WIN_WIDTH, WIN_HEIGHT, SHELL_RADIUS);
    push_left_rail(&mut scene, &model.version, &model.arch, &steps, false);
    push_window_chrome(
        &mut scene,
        Rect::new(560.0, 12.0, 32.0, 24.0),
        Rect::new(594.0, 12.0, 32.0, 24.0),
        SetupIcon::Minimize.key(),
        SetupIcon::Close.key(),
        &t(lang, "a11y_minimize"),
        &t(lang, "a11y_close"),
        focused,
        show_focus,
    );

    let mut groups = Vec::new();
    match &model.screen {
        SetupScreen::Welcome {
            install_dir,
            desktop_shortcut,
            start_with_windows,
            required_bytes,
        } => {
            draw_setup_welcome(
                &mut scene,
                lang,
                install_dir,
                *desktop_shortcut,
                *start_with_windows,
                *required_bytes,
                focused,
                show_focus,
            );
            groups.push(FocusGroup::Row(vec![
                LayerId::from("path-box"),
                LayerId::from("btn-browse"),
            ]));
            groups.push(FocusGroup::Single(LayerId::from("opt-desktop")));
            groups.push(FocusGroup::Single(LayerId::from("opt-autostart")));
            groups.push(FocusGroup::Row(vec![
                LayerId::from("btn-cancel"),
                LayerId::from("btn-install"),
            ]));
        }
        SetupScreen::Progress {
            stage_label,
            percent,
            current_file,
            done_bytes,
            total_bytes,
            install_dir,
            tasks,
            is_update,
        } => {
            draw_setup_progress(
                &mut scene,
                lang,
                stage_label,
                *percent,
                current_file,
                *done_bytes,
                *total_bytes,
                install_dir,
                tasks,
                *is_update,
            );
        }
        SetupScreen::Done {
            install_dir,
            desktop_shortcut,
            start_with_windows,
            elapsed_secs,
        } => {
            draw_setup_done(
                &mut scene,
                lang,
                &model.version,
                install_dir,
                *desktop_shortcut,
                *start_with_windows,
                *elapsed_secs,
                focused,
                show_focus,
            );
            groups.push(FocusGroup::Row(vec![
                LayerId::from("btn-close"),
                LayerId::from("btn-launch"),
            ]));
        }
        SetupScreen::Error {
            title,
            subtitle,
            detail,
            show_guide,
        } => {
            draw_setup_error(
                &mut scene,
                lang,
                title,
                subtitle,
                detail,
                *show_guide,
                focused,
                show_focus,
            );
            if *show_guide {
                groups.push(FocusGroup::Single(LayerId::from("btn-guide")));
            }
            groups.push(FocusGroup::Row(vec![
                LayerId::from("btn-close"),
                LayerId::from("btn-retry"),
            ]));
        }
    }

    groups.push(FocusGroup::Row(vec![
        LayerId::from("chrome-min"),
        LayerId::from("chrome-close"),
    ]));
    push_window_rim(
        &mut scene,
        WIN_WIDTH,
        WIN_HEIGHT,
        SHELL_RADIUS,
        14.0,
        SHELL_SHEEN,
    );
    (scene, groups)
}

fn setup_steps(lang: Lang, screen: &SetupScreen) -> Vec<StepSpec> {
    let (s1, s2, s3) = match screen {
        SetupScreen::Welcome { .. } => (StepState::Active, StepState::Pending, StepState::Pending),
        SetupScreen::Progress { .. } | SetupScreen::Error { .. } => {
            (StepState::Done, StepState::Active, StepState::Pending)
        }
        SetupScreen::Done { .. } => (StepState::Done, StepState::Done, StepState::DoneHighlight),
    };
    vec![
        StepSpec {
            num: "1",
            label: t(lang, "step_setup"),
            state: s1,
        },
        StepSpec {
            num: "2",
            label: t(lang, "step_install"),
            state: s2,
        },
        StepSpec {
            num: "3",
            label: t(lang, "step_ready"),
            state: s3,
        },
    ]
}
