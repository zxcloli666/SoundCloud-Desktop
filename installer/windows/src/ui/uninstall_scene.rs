use sc_i18n::Lang;
use scd_native_ui::FocusGroup;
use scd_native_ui::dialog::theme::{
    FIELD_BG, FIELD_BORDER, SHELL_SHEEN, TEXT_BODY, TEXT_BRIGHT, TEXT_MUTED, TEXT_SUBTLE,
    button_width,
};
use scd_native_ui::dialog::{
    ButtonTone, DialogButtonSpec, push_button, push_checkbox_row, push_field_label,
    push_footer_with_width, push_size_pill, push_window_base, push_window_chrome, push_window_rim,
    svg_icon, text_mono, text_sans,
};
use scd_paint::{
    Border, CornerRadii, FontWeight, Layer, LayerId, LayerKind, Paint, Rect, Scene, TextAlign,
};

use crate::i18n::{format_bytes, t};
use crate::icons::SetupIcon;
use crate::ui::rail::push_left_rail;
use crate::ui::steps::{StepSpec, StepState};
use crate::ui::uninstall_states::{
    draw_uninstall_done, draw_uninstall_error, draw_uninstall_removing,
};
use crate::ui::{SHELL_RADIUS, UninstallModel, UninstallScreen, WIN_HEIGHT, WIN_WIDTH};

pub fn build_uninstall_scene(
    model: &UninstallModel,
    scale: f32,
    focused: Option<&LayerId>,
    show_focus: bool,
) -> (Scene, Vec<FocusGroup>) {
    let mut scene = Scene::new(WIN_WIDTH, WIN_HEIGHT, scale);
    let lang = model.lang;
    let steps = uninstall_steps(lang, &model.screen);

    push_window_base(&mut scene, WIN_WIDTH, WIN_HEIGHT, SHELL_RADIUS);
    push_left_rail(
        &mut scene,
        &model.version,
        &t(lang, "uninstaller_tag"),
        &steps,
        true,
    );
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
        UninstallScreen::Confirm {
            install_dir,
            app_bytes,
            data_bytes,
            keep_data,
        } => {
            draw_confirm(
                &mut scene,
                lang,
                install_dir,
                *app_bytes,
                *data_bytes,
                *keep_data,
                focused,
                show_focus,
            );
            groups.push(FocusGroup::Single(LayerId::from("opt-keep-data")));
            groups.push(FocusGroup::Row(vec![
                LayerId::from("btn-cancel"),
                LayerId::from("btn-uninstall"),
            ]));
        }
        UninstallScreen::Progress {
            stage_label,
            percent,
            install_dir,
        } => {
            draw_uninstall_removing(&mut scene, lang, stage_label, *percent, install_dir);
        }
        UninstallScreen::Done { kept_data } => {
            draw_uninstall_done(&mut scene, lang, *kept_data, focused, show_focus);
            groups.push(FocusGroup::Single(LayerId::from("btn-close")));
        }
        UninstallScreen::Error { detail } => {
            draw_uninstall_error(&mut scene, lang, detail, focused, show_focus);
            groups.push(FocusGroup::Single(LayerId::from("btn-close")));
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

fn uninstall_steps(lang: Lang, screen: &UninstallScreen) -> Vec<StepSpec> {
    let (s1, s2) = match screen {
        UninstallScreen::Confirm { .. } => (StepState::Active, StepState::Pending),
        UninstallScreen::Progress { .. } | UninstallScreen::Error { .. } => {
            (StepState::Done, StepState::Active)
        }
        UninstallScreen::Done { .. } => (StepState::Done, StepState::DoneHighlight),
    };
    vec![
        StepSpec {
            num: "1",
            label: t(lang, "step_confirm"),
            state: s1,
        },
        StepSpec {
            num: "2",
            label: t(lang, "step_remove"),
            state: s2,
        },
    ]
}

#[allow(clippy::too_many_arguments)]
fn draw_confirm(
    scene: &mut Scene,
    lang: Lang,
    install_dir: &str,
    app_bytes: u64,
    data_bytes: u64,
    keep_data: bool,
    focused: Option<&LayerId>,
    show_focus: bool,
) {
    scene.layers.push(text_sans(
        "uninst-h1",
        t(lang, "uninstall_title"),
        Rect::new(250.0, 74.0, 364.0, 26.0),
        20.0,
        FontWeight::BOLD,
        TEXT_BRIGHT,
        TextAlign::Left,
    ));
    scene.layers.push(text_sans(
        "uninst-sub",
        t(lang, "uninstall_sub"),
        Rect::new(250.0, 103.0, 364.0, 18.0),
        12.5,
        FontWeight::NORMAL,
        TEXT_MUTED,
        TextAlign::Left,
    ));
    push_field_label(
        scene,
        "uninst-folder-lbl",
        &t(lang, "installed_folder"),
        250.0,
        138.0,
        364.0,
    );

    let box_rect = Rect::new(250.0, 159.0, 364.0, 38.0);
    scene.layers.push(Layer::new(
        "uninst-path-box",
        LayerKind::RoundedRect {
            rect: box_rect,
            radii: CornerRadii::uniform(8.0),
            fill: Paint::Solid(FIELD_BG.into()),
            border: Some(Border::solid(1.0, FIELD_BORDER)),
        },
    ));
    scene.layers.push(svg_icon(
        "uninst-path-ic",
        Rect::new(261.0, 171.0, 14.0, 14.0),
        SetupIcon::Folder.key(),
        TEXT_SUBTLE,
    ));
    let app_size = format_bytes(app_bytes);
    let pill_w = (app_size.chars().count() as f32 * 6.5 + 14.0).clamp(48.0, 82.0);
    let pill_rect = Rect::new(box_rect.right() - 11.0 - pill_w, 168.0, pill_w, 20.0);
    scene.layers.push(text_mono(
        "uninst-path-val",
        install_dir,
        Rect::new(283.0, 159.0, (pill_rect.x - 291.0).max(80.0), 38.0),
        11.0,
        FontWeight::NORMAL,
        TEXT_BODY,
        TextAlign::Left,
    ));
    push_size_pill(scene, "uninst-app-size", pill_rect, &app_size);

    let data_size = format_bytes(data_bytes);
    push_checkbox_row(
        scene,
        "opt-keep-data",
        Rect::new(250.0, 213.0, 364.0, 54.0),
        &t(lang, "keep_data_title"),
        Some(&t(lang, "keep_data_sub")),
        Some(&data_size),
        SetupIcon::Check.key(),
        keep_data,
        focused,
        show_focus,
    );

    let meta = if keep_data {
        t(lang, "data_preserved")
    } else {
        t(lang, "data_removed")
    };
    push_footer_with_width(scene, 250.0, 332.0, 364.0, &meta, 168.0);

    let uninst_lbl = t(lang, "uninstall");
    let cancel_lbl = t(lang, "cancel");
    let uninst_w = button_width(&uninst_lbl, true, 108.0);
    let cancel_w = button_width(&cancel_lbl, false, 76.0);
    let uninst_rect = Rect::new(614.0 - uninst_w, 344.0, uninst_w, 34.0);
    let cancel_rect = Rect::new(uninst_rect.x - 8.0 - cancel_w, 344.0, cancel_w, 34.0);
    push_button(
        scene,
        DialogButtonSpec {
            id: "btn-cancel",
            rect: cancel_rect,
            radius: 8.0,
            label: &cancel_lbl,
            icon_key: None,
            tone: ButtonTone::Ghost,
        },
        focused,
        show_focus,
    );
    push_button(
        scene,
        DialogButtonSpec {
            id: "btn-uninstall",
            rect: uninst_rect,
            radius: 8.0,
            label: &uninst_lbl,
            icon_key: Some(SetupIcon::Trash.key()),
            tone: ButtonTone::Danger,
        },
        focused,
        show_focus,
    );
}
